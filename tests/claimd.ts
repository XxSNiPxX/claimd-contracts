import * as anchor from "@coral-xyz/anchor";
import { Program, BN } from "@coral-xyz/anchor";
import { Claimd } from "../target/types/claimd";
import {
  PublicKey,
  Keypair,
  SystemProgram,
  LAMPORTS_PER_SOL,
  SYSVAR_RENT_PUBKEY,
  Transaction,
} from "@solana/web3.js";
import {
  TOKEN_2022_PROGRAM_ID,
  ASSOCIATED_TOKEN_PROGRAM_ID,
  getAccount,
  createTransferCheckedInstruction,
} from "@solana/spl-token";
import { assert, expect } from "chai";

import {
  airdrop,
  ata2022,
  configPda,
  dropPda,
  giftPda,
  redemptionPda,
  vaultPda,
} from "./utils";

describe("claimd", () => {
  const provider = anchor.AnchorProvider.env();
  // Pin commitment to "confirmed" for every .rpc() call. Without this,
  // .rpc() returns at the provider's default (typically "processed")
  // while direct reads like `getAccount(conn, ata, "confirmed", ...)`
  // ask for "confirmed" and can observe pre-state — producing
  // TokenAccountNotFoundError or stale isFrozen flags right after
  // a successful transaction.
  provider.opts.commitment = "confirmed";
  provider.opts.preflightCommitment = "confirmed";
  anchor.setProvider(provider);
  const program = anchor.workspace.Claimd as Program<Claimd>;
  const connection = provider.connection;

  const admin = Keypair.generate();
  const treasury = Keypair.generate();
  const buyer = Keypair.generate();
  const buyer2 = Keypair.generate();
  const recipient = Keypair.generate();
  const stranger = Keypair.generate();

  const [config] = configPda(program.programId);

  const DROP_ID_SOL = new BN(1);
  const DROP_ID_PAUSE = new BN(2);
  const DROP_ID_SOLDOUT = new BN(3);
  const DROP_ID_RELEASE_BLOCKED = new BN(4);
  const DROP_ID_REFUND = new BN(5);
  const DROP_ID_GIFT = new BN(10);

  const solMintKp = Keypair.generate();
  const releaseBlockedMintKp = Keypair.generate();
  const refundMintKp = Keypair.generate();
  const giftMintKp = Keypair.generate();

  before(async () => {
    for (const kp of [admin, buyer, buyer2, recipient, stranger, treasury]) {
      await airdrop(connection, kp.publicKey, 10);
    }
  });

  describe("initialize_platform", () => {
    it("initializes the platform config PDA", async () => {
      await program.methods
        .initializePlatform()
        .accounts({
          authority: admin.publicKey,
          treasury: treasury.publicKey,
          config,
          systemProgram: SystemProgram.programId,
        })
        .signers([admin])
        .rpc();

      const cfg = await program.account.platformConfig.fetch(config);
      assert.ok(cfg.authority.equals(admin.publicKey));
      assert.ok(cfg.treasury.equals(treasury.publicKey));
    });

    it("rejects double-initialization", async () => {
      try {
        await program.methods
          .initializePlatform()
          .accounts({
            authority: admin.publicKey,
            treasury: treasury.publicKey,
            config,
            systemProgram: SystemProgram.programId,
          })
          .signers([admin])
          .rpc();
        assert.fail("should have failed");
      } catch (e: any) {
        expect(e.toString()).to.match(/already in use|0x0/i);
      }
    });
  });

  describe("drop management", () => {
    it("creates a SOL-priced drop", async () => {
      const [drop] = dropPda(program.programId, DROP_ID_SOL);
      await program.methods
        .createDrop(
          DROP_ID_SOL,
          "Mystery Box S1",
          "https://example.com/s1.json",
          new BN(0),
          new BN(LAMPORTS_PER_SOL),
          new BN(10),
        )
        .accounts({
          authority: admin.publicKey,
          config,
          drop,
          systemProgram: SystemProgram.programId,
        })
        .signers([admin])
        .rpc();

      const d = await program.account.drop.fetch(drop);
      assert.equal(d.dropId.toString(), DROP_ID_SOL.toString());
      assert.equal(d.maxSupply.toNumber(), 10);
      assert.equal(d.minted.toNumber(), 0);
      assert.equal(d.active, true);
    });

    it("rejects drop creation by non-admin", async () => {
      const [drop] = dropPda(program.programId, new BN(99));
      try {
        await program.methods
          .createDrop(
            new BN(99),
            "Hijack",
            "uri",
            new BN(0),
            new BN(LAMPORTS_PER_SOL),
            new BN(1),
          )
          .accounts({
            authority: stranger.publicKey,
            config,
            drop,
            systemProgram: SystemProgram.programId,
          })
          .signers([stranger])
          .rpc();
        assert.fail("non-admin should not be able to create drops");
      } catch (e: any) {
        expect(e.toString()).to.match(/NotPlatformAuthority|has_one/);
      }
    });

    it("updates the drop price", async () => {
      const [drop] = dropPda(program.programId, DROP_ID_SOL);
      await program.methods
        .updateDrop(null, new BN(2 * LAMPORTS_PER_SOL), null, null)
        .accounts({
          authority: admin.publicKey,
          config,
          drop,
        })
        .signers([admin])
        .rpc();

      const d = await program.account.drop.fetch(drop);
      assert.equal(d.priceSol.toString(), (2 * LAMPORTS_PER_SOL).toString());

      await program.methods
        .updateDrop(null, new BN(LAMPORTS_PER_SOL), null, null)
        .accounts({ authority: admin.publicKey, config, drop })
        .signers([admin])
        .rpc();
    });
  });

  describe("purchase_drop_sol", () => {
    it("mints an NFT and funds the SOL escrow", async () => {
      const [drop] = dropPda(program.programId, DROP_ID_SOL);
      const mint = solMintKp.publicKey;
      const [redemption] = redemptionPda(program.programId, mint);
      const [vault] = vaultPda(program.programId, mint);
      const buyerAta = ata2022(mint, buyer.publicKey);

      const buyerLamportsBefore = await connection.getBalance(buyer.publicKey);

      await program.methods
        .purchaseDropSol()
        .accounts({
          buyer: buyer.publicKey,
          config,
          drop,
          mint,
          buyerTokenAccount: buyerAta,
          redemption,
          vault,
          tokenProgram: TOKEN_2022_PROGRAM_ID,
          associatedTokenProgram: ASSOCIATED_TOKEN_PROGRAM_ID,
          systemProgram: SystemProgram.programId,
          rent: SYSVAR_RENT_PUBKEY,
        })
        .signers([buyer, solMintKp])
        .rpc();

      const ataInfo = await getAccount(
        connection,
        buyerAta,
        "confirmed",
        TOKEN_2022_PROGRAM_ID,
      );
      assert.equal(Number(ataInfo.amount), 1);

      const r = await program.account.redemption.fetch(redemption);
      assert.ok(r.originalPurchaser.equals(buyer.publicKey));
      assert.ok(r.currentOwner.equals(buyer.publicKey));
      assert.equal(r.redeemed, false);
      assert.equal(r.frozen, false);
      assert.equal(r.paymentIsSol, true);
      assert.equal(r.paymentAmount.toString(), LAMPORTS_PER_SOL.toString());

      const v = await program.account.escrowVault.fetch(vault);
      assert.equal(v.amount.toString(), LAMPORTS_PER_SOL.toString());
      assert.equal(v.isSol, true);

      const d = await program.account.drop.fetch(drop);
      assert.equal(d.minted.toNumber(), 1);

      const buyerLamportsAfter = await connection.getBalance(buyer.publicKey);
      assert.isAbove(
        buyerLamportsBefore - buyerLamportsAfter,
        LAMPORTS_PER_SOL,
      );
    });

    it("blocks purchase when drop is paused", async () => {
      const [drop] = dropPda(program.programId, DROP_ID_PAUSE);
      await program.methods
        .createDrop(
          DROP_ID_PAUSE,
          "Paused",
          "uri",
          new BN(0),
          new BN(LAMPORTS_PER_SOL),
          new BN(1),
        )
        .accounts({
          authority: admin.publicKey,
          config,
          drop,
          systemProgram: SystemProgram.programId,
        })
        .signers([admin])
        .rpc();
      await program.methods
        .pauseDrop(true)
        .accounts({ authority: admin.publicKey, config, drop })
        .signers([admin])
        .rpc();

      const mint = Keypair.generate();
      const [redemption] = redemptionPda(program.programId, mint.publicKey);
      const [vault] = vaultPda(program.programId, mint.publicKey);
      const ata = ata2022(mint.publicKey, buyer.publicKey);

      try {
        await program.methods
          .purchaseDropSol()
          .accounts({
            buyer: buyer.publicKey,
            config,
            drop,
            mint: mint.publicKey,
            buyerTokenAccount: ata,
            redemption,
            vault,
            tokenProgram: TOKEN_2022_PROGRAM_ID,
            associatedTokenProgram: ASSOCIATED_TOKEN_PROGRAM_ID,
            systemProgram: SystemProgram.programId,
            rent: SYSVAR_RENT_PUBKEY,
          })
          .signers([buyer, mint])
          .rpc();
        assert.fail("paused drop should reject purchases");
      } catch (e: any) {
        expect(String(e)).to.match(/DropInactive|AnchorError|Constraint/i);
      }
    });

    it("blocks purchase when sold out", async () => {
      const [drop] = dropPda(program.programId, DROP_ID_SOLDOUT);
      await program.methods
        .createDrop(
          DROP_ID_SOLDOUT,
          "1-supply",
          "uri",
          new BN(0),
          new BN(LAMPORTS_PER_SOL / 10),
          new BN(1),
        )
        .accounts({
          authority: admin.publicKey,
          config,
          drop,
          systemProgram: SystemProgram.programId,
        })
        .signers([admin])
        .rpc();

      const mint1 = Keypair.generate();
      const mint2 = Keypair.generate();

      await program.methods
        .purchaseDropSol()
        .accounts({
          buyer: buyer2.publicKey,
          config,
          drop,
          mint: mint1.publicKey,
          buyerTokenAccount: ata2022(mint1.publicKey, buyer2.publicKey),
          redemption: redemptionPda(program.programId, mint1.publicKey)[0],
          vault: vaultPda(program.programId, mint1.publicKey)[0],
          tokenProgram: TOKEN_2022_PROGRAM_ID,
          associatedTokenProgram: ASSOCIATED_TOKEN_PROGRAM_ID,
          systemProgram: SystemProgram.programId,
          rent: SYSVAR_RENT_PUBKEY,
        })
        .signers([buyer2, mint1])
        .rpc();

      try {
        await program.methods
          .purchaseDropSol()
          .accounts({
            buyer: buyer2.publicKey,
            config,
            drop,
            mint: mint2.publicKey,
            buyerTokenAccount: ata2022(mint2.publicKey, buyer2.publicKey),
            redemption: redemptionPda(program.programId, mint2.publicKey)[0],
            vault: vaultPda(program.programId, mint2.publicKey)[0],
            tokenProgram: TOKEN_2022_PROGRAM_ID,
            associatedTokenProgram: ASSOCIATED_TOKEN_PROGRAM_ID,
            systemProgram: SystemProgram.programId,
            rent: SYSVAR_RENT_PUBKEY,
          })
          .signers([buyer2, mint2])
          .rpc();
        assert.fail("sold-out drop should reject purchases");
      } catch (e: any) {
        expect(String(e)).to.match(/DropSoldOut|DropInactive|AnchorError/i);
      }
    });
  });

  describe("gift delegation", () => {
    let giftDrop: PublicKey;
    let giftMint: PublicKey;
    let buyerAta: PublicKey;

    before(async () => {
      [giftDrop] = dropPda(program.programId, DROP_ID_GIFT);
      await program.methods
        .createDrop(
          DROP_ID_GIFT,
          "Gift Drop",
          "uri",
          new BN(0),
          new BN(LAMPORTS_PER_SOL / 10),
          new BN(5),
        )
        .accounts({
          authority: admin.publicKey,
          config,
          drop: giftDrop,
          systemProgram: SystemProgram.programId,
        })
        .signers([admin])
        .rpc();

      giftMint = giftMintKp.publicKey;
      const [redemption] = redemptionPda(program.programId, giftMint);
      const [vault] = vaultPda(program.programId, giftMint);
      buyerAta = ata2022(giftMint, buyer.publicKey);

      await program.methods
        .purchaseDropSol()
        .accounts({
          buyer: buyer.publicKey,
          config,
          drop: giftDrop,
          mint: giftMint,
          buyerTokenAccount: buyerAta,
          redemption,
          vault,
          tokenProgram: TOKEN_2022_PROGRAM_ID,
          associatedTokenProgram: ASSOCIATED_TOKEN_PROGRAM_ID,
          systemProgram: SystemProgram.programId,
          rent: SYSVAR_RENT_PUBKEY,
        })
        .signers([buyer, giftMintKp])
        .rpc();
    });

    it("creates a gift delegation and freezes the token account", async () => {
      const [redemption] = redemptionPda(program.programId, giftMint);
      const [gift] = giftPda(program.programId, giftMint);

      await program.methods
        .createGiftDelegation(recipient.publicKey, null)
        .accounts({
          owner: buyer.publicKey,
          mint: giftMint,
          ownerTokenAccount: buyerAta,
          redemption,
          gift,
          tokenProgram: TOKEN_2022_PROGRAM_ID,
          systemProgram: SystemProgram.programId,
        })
        .signers([buyer])
        .rpc();

      const r = await program.account.redemption.fetch(redemption);
      assert.equal(r.frozen, true);
      assert.ok(r.redemptionDelegate.equals(recipient.publicKey));

      const ataInfo = await getAccount(
        connection,
        buyerAta,
        "confirmed",
        TOKEN_2022_PROGRAM_ID,
      );
      assert.equal(ataInfo.isFrozen, true);
    });

    it("blocks transfer while delegation is active", async () => {
      const targetAta = ata2022(giftMint, stranger.publicKey);
      try {
        const tx = new Transaction().add(
          createTransferCheckedInstruction(
            buyerAta,
            giftMint,
            targetAta,
            buyer.publicKey,
            1,
            0,
            [],
            TOKEN_2022_PROGRAM_ID,
          ),
        );
        await provider.sendAndConfirm(tx, [buyer]);
        assert.fail("frozen account should not be transferable");
      } catch (e: any) {
        expect(e.toString()).to.match(/frozen|0x11|invalid/i);
      }
    });

    it("rejects revoke from non-delegator", async () => {
      const [redemption] = redemptionPda(program.programId, giftMint);
      const [gift] = giftPda(program.programId, giftMint);

      try {
        await program.methods
          .revokeGiftDelegation()
          .accounts({
            delegator: stranger.publicKey,
            mint: giftMint,
            ownerTokenAccount: buyerAta,
            redemption,
            gift,
            tokenProgram: TOKEN_2022_PROGRAM_ID,
          })
          .signers([stranger])
          .rpc();
        assert.fail("only delegator can revoke");
      } catch (e: any) {
        expect(String(e)).to.match(/NotGiftDelegator|AnchorError|Constraint/i);
      }
    });

    it("revokes a gift delegation and thaws the account", async () => {
      const [redemption] = redemptionPda(program.programId, giftMint);
      const [gift] = giftPda(program.programId, giftMint);

      await program.methods
        .revokeGiftDelegation()
        .accounts({
          delegator: buyer.publicKey,
          mint: giftMint,
          ownerTokenAccount: buyerAta,
          redemption,
          gift,
          tokenProgram: TOKEN_2022_PROGRAM_ID,
        })
        .signers([buyer])
        .rpc();

      const r = await program.account.redemption.fetch(redemption);
      assert.equal(r.frozen, false);
      assert.isNull(r.redemptionDelegate);

      const ataInfo = await getAccount(
        connection,
        buyerAta,
        "confirmed",
        TOKEN_2022_PROGRAM_ID,
      );
      assert.equal(ataInfo.isFrozen, false);
    });

    it("can re-delegate, claim, and have the recipient redeem", async () => {
      const [redemption] = redemptionPda(program.programId, giftMint);
      const [gift] = giftPda(program.programId, giftMint);

      await program.methods
        .createGiftDelegation(recipient.publicKey, null)
        .accounts({
          owner: buyer.publicKey,
          mint: giftMint,
          ownerTokenAccount: buyerAta,
          redemption,
          gift,
          tokenProgram: TOKEN_2022_PROGRAM_ID,
          systemProgram: SystemProgram.programId,
        })
        .signers([buyer])
        .rpc();

      await program.methods
        .claimGift()
        .accounts({
          recipient: recipient.publicKey,
          mint: giftMint,
          gift,
          redemption,
        })
        .signers([recipient])
        .rpc();

      const g = await program.account.giftDelegation.fetch(gift);
      assert.equal(g.claimed, true);

      try {
        await program.methods
          .redeemNft()
          .accounts({
            redeemer: buyer.publicKey,
            mint: giftMint,
            nftTokenAccount: buyerAta,
            redemption,
            gift,
            tokenProgram: TOKEN_2022_PROGRAM_ID,
          })
          .signers([buyer])
          .rpc();
        assert.fail("owner cannot redeem when delegate has claimed");
      } catch (e: any) {
        expect(String(e)).to.match(/InvalidRedeemer|AnchorError/i);
      }

      await program.methods
        .redeemNft()
        .accounts({
          redeemer: recipient.publicKey,
          mint: giftMint,
          nftTokenAccount: buyerAta,
          redemption,
          gift,
          tokenProgram: TOKEN_2022_PROGRAM_ID,
        })
        .signers([recipient])
        .rpc();

      const r = await program.account.redemption.fetch(redemption);
      assert.equal(r.redeemed, true);
      assert.ok(r.redeemedBy.equals(recipient.publicKey));
      assert.ok(r.originalPurchaser.equals(buyer.publicKey));
    });

    it("rejects further redemption attempts", async () => {
      const [redemption] = redemptionPda(program.programId, giftMint);
      const [gift] = giftPda(program.programId, giftMint);

      try {
        await program.methods
          .redeemNft()
          .accounts({
            redeemer: recipient.publicKey,
            mint: giftMint,
            nftTokenAccount: buyerAta,
            redemption,
            gift,
            tokenProgram: TOKEN_2022_PROGRAM_ID,
          })
          .signers([recipient])
          .rpc();
        assert.fail("already-redeemed NFT cannot be redeemed twice");
      } catch (e: any) {
        expect(String(e)).to.match(/AlreadyRedeemed|AnchorError/i);
      }
    });
  });

  describe("delivery confirmation + escrow release", () => {
    it("admin confirms delivery and releases SOL escrow to treasury", async () => {
      const mint = solMintKp.publicKey;
      const [redemption] = redemptionPda(program.programId, mint);
      const [vault] = vaultPda(program.programId, mint);
      const buyerAta = ata2022(mint, buyer.publicKey);

      await program.methods
        .redeemNft()
        .accounts({
          redeemer: buyer.publicKey,
          mint,
          nftTokenAccount: buyerAta,
          redemption,
          gift: null,
          tokenProgram: TOKEN_2022_PROGRAM_ID,
        })
        .signers([buyer])
        .rpc();

      await program.methods
        .confirmDelivery()
        .accounts({
          authority: admin.publicKey,
          config,
          redemption,
        })
        .signers([admin])
        .rpc();

      const treasuryBefore = await connection.getBalance(treasury.publicKey);
      await program.methods
        .releaseEscrow()
        .accounts({
          authority: admin.publicKey,
          config,
          redemption,
          vault,
          treasury: treasury.publicKey,
        })
        .signers([admin])
        .rpc();
      const treasuryAfter = await connection.getBalance(treasury.publicKey);

      assert.equal(treasuryAfter - treasuryBefore, LAMPORTS_PER_SOL);

      const r = await program.account.redemption.fetch(redemption);
      assert.equal(r.escrowReleased, true);
    });

    it("rejects release before delivery confirmation", async () => {
      const mint = releaseBlockedMintKp.publicKey;
      const [drop] = dropPda(program.programId, DROP_ID_RELEASE_BLOCKED);
      const [redemption] = redemptionPda(program.programId, mint);
      const [vault] = vaultPda(program.programId, mint);
      const buyerAta = ata2022(mint, buyer.publicKey);

      await program.methods
        .createDrop(
          DROP_ID_RELEASE_BLOCKED,
          "Release Blocked",
          "uri",
          new BN(0),
          new BN(LAMPORTS_PER_SOL),
          new BN(1),
        )
        .accounts({
          authority: admin.publicKey,
          config,
          drop,
          systemProgram: SystemProgram.programId,
        })
        .signers([admin])
        .rpc();

      await program.methods
        .purchaseDropSol()
        .accounts({
          buyer: buyer.publicKey,
          config,
          drop,
          mint,
          buyerTokenAccount: buyerAta,
          redemption,
          vault,
          tokenProgram: TOKEN_2022_PROGRAM_ID,
          associatedTokenProgram: ASSOCIATED_TOKEN_PROGRAM_ID,
          systemProgram: SystemProgram.programId,
          rent: SYSVAR_RENT_PUBKEY,
        })
        .signers([buyer, releaseBlockedMintKp])
        .rpc();

      try {
        await program.methods
          .releaseEscrow()
          .accounts({
            authority: admin.publicKey,
            config,
            redemption,
            vault,
            treasury: treasury.publicKey,
          })
          .signers([admin])
          .rpc();
        assert.fail("release without delivery_confirmed should fail");
      } catch (e: any) {
        expect(String(e)).to.match(
          /DeliveryNotConfirmed|AnchorError|Constraint/i,
        );
      }
    });
  });

  describe("refund_escrow", () => {
    it("refunds SOL to original purchaser", async () => {
      const [drop] = dropPda(program.programId, DROP_ID_REFUND);
      const mint = refundMintKp.publicKey;
      const [redemption] = redemptionPda(program.programId, mint);
      const [vault] = vaultPda(program.programId, mint);
      const buyerAta = ata2022(mint, buyer.publicKey);

      await program.methods
        .createDrop(
          DROP_ID_REFUND,
          "Refund Drop",
          "uri",
          new BN(0),
          new BN(LAMPORTS_PER_SOL / 2),
          new BN(1),
        )
        .accounts({
          authority: admin.publicKey,
          config,
          drop,
          systemProgram: SystemProgram.programId,
        })
        .signers([admin])
        .rpc();

      await program.methods
        .purchaseDropSol()
        .accounts({
          buyer: buyer.publicKey,
          config,
          drop,
          mint,
          buyerTokenAccount: buyerAta,
          redemption,
          vault,
          tokenProgram: TOKEN_2022_PROGRAM_ID,
          associatedTokenProgram: ASSOCIATED_TOKEN_PROGRAM_ID,
          systemProgram: SystemProgram.programId,
          rent: SYSVAR_RENT_PUBKEY,
        })
        .signers([buyer, refundMintKp])
        .rpc();

      const buyerLamportsBefore = await connection.getBalance(buyer.publicKey);

      await program.methods
        .refundEscrow()
        .accounts({
          authority: admin.publicKey,
          config,
          redemption,
          vault,
          originalPurchaser: buyer.publicKey,
        })
        .signers([admin])
        .rpc();

      const buyerLamportsAfter = await connection.getBalance(buyer.publicKey);
      assert.equal(
        buyerLamportsAfter - buyerLamportsBefore,
        LAMPORTS_PER_SOL / 2,
        "buyer should receive full refund",
      );

      const r = await program.account.redemption.fetch(redemption);
      assert.equal(r.refunded, true);
    });

    it("rejects release after refund", async () => {
      const mint = refundMintKp.publicKey;
      const [redemption] = redemptionPda(program.programId, mint);
      const [vault] = vaultPda(program.programId, mint);

      try {
        await program.methods
          .releaseEscrow()
          .accounts({
            authority: admin.publicKey,
            config,
            redemption,
            vault,
            treasury: treasury.publicKey,
          })
          .signers([admin])
          .rpc();
        assert.fail("cannot release after refund");
      } catch (e: any) {
        expect(String(e)).to.match(
          /EscrowAlreadyRefunded|AlreadyRefunded|AnchorError/i,
        );
      }
    });
  });
});
