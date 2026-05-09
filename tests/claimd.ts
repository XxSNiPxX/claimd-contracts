// tests/claimd.ts

import * as anchor from "@coral-xyz/anchor";

import { Program, BN } from "@coral-xyz/anchor";

import { Claimd } from "../target/types/claimd";

import { Keypair, SystemProgram, LAMPORTS_PER_SOL } from "@solana/web3.js";

import { assert, expect } from "chai";

import {
  airdrop,
  configPda,
  skuPda,
  campaignPda,
  campaignSkuPda,
  vaultPda,
  winnerPda,
} from "./utils";

describe("claimd", () => {
  const provider = anchor.AnchorProvider.env();

  // =====================================================
  // Provider Setup
  // =====================================================

  provider.opts.commitment = "confirmed";

  provider.opts.preflightCommitment = "confirmed";

  anchor.setProvider(provider);

  const program = anchor.workspace.Claimd as Program<Claimd>;

  const connection = provider.connection;

  // =====================================================
  // Wallets
  // =====================================================

  const admin = Keypair.generate();

  const treasury = Keypair.generate();

  const creator = Keypair.generate();

  const winner1 = Keypair.generate();

  const winner2 = Keypair.generate();

  const stranger = Keypair.generate();

  // =====================================================
  // PDA
  // =====================================================

  const [config] = configPda(program.programId);

  // =====================================================
  // Constants
  // =====================================================

  const SKU_ID = new BN(1);

  const SECOND_SKU_ID = new BN(2);

  const CAMPAIGN_ID = new BN(1);

  const TOKEN_MINT = Keypair.generate().publicKey;

  // =====================================================
  // Setup
  // =====================================================

  before(async () => {
    for (const kp of [admin, treasury, creator, winner1, winner2, stranger]) {
      await airdrop(connection, kp.publicKey, 20);
    }
  });

  // =====================================================
  // initialize_platform
  // =====================================================

  describe("initialize_platform", () => {
    it("initializes platform config PDA", async () => {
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

      assert.equal(cfg.campaignCount.toNumber(), 0);

      assert.equal(cfg.skuCount.toNumber(), 0);
    });

    it("rejects double initialization", async () => {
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

        assert.fail("should fail");
      } catch (e: any) {
        expect(String(e)).to.match(/already in use|0x0/i);
      }
    });
  });

  // =====================================================
  // SKU Lifecycle
  // =====================================================

  describe("sku lifecycle", () => {
    const [sku] = skuPda(program.programId, SKU_ID);

    it("creates a global sku", async () => {
      await program.methods
        .createSku(
          "Claimd Hoodie",
          "Premium embroidered hoodie",
          "https://example.com/hoodie.png",
        )
        .accounts({
          authority: admin.publicKey,

          config,

          sku,

          systemProgram: SystemProgram.programId,
        })
        .signers([admin])
        .rpc();

      const skuAccount = await program.account.sku.fetch(sku);

      assert.equal(skuAccount.skuId.toString(), "1");

      assert.equal(skuAccount.title, "Claimd Hoodie");

      assert.equal(skuAccount.active, true);
    });

    it("updates sku metadata", async () => {
      await program.methods
        .updateSku("Claimd Hoodie V2", null, null, true)
        .accounts({
          authority: admin.publicKey,

          config,

          sku,
        })
        .signers([admin])
        .rpc();

      const skuAccount = await program.account.sku.fetch(sku);

      assert.equal(skuAccount.title, "Claimd Hoodie V2");
    });

    it("rejects non-admin sku creation", async () => {
      const [badSku] = skuPda(program.programId, SECOND_SKU_ID);

      try {
        await program.methods
          .createSku("Hack", "Hack", "Hack")
          .accounts({
            authority: stranger.publicKey,

            config,

            sku: badSku,

            systemProgram: SystemProgram.programId,
          })
          .signers([stranger])
          .rpc();

        assert.fail("should fail");
      } catch (e: any) {
        expect(String(e)).to.match(
          /NotPlatformAuthority|Unauthorized|has_one/i,
        );
      }
    });
  });

  // =====================================================
  // Campaign Lifecycle
  // =====================================================

  describe("campaign lifecycle", () => {
    const [campaign] = campaignPda(program.programId, CAMPAIGN_ID);

    const [vault] = vaultPda(program.programId, campaign);

    it("creates campaign and escrows funds", async () => {
      const creatorBefore = await connection.getBalance(creator.publicKey);

      await program.methods
        .createCampaign(
          new BN(LAMPORTS_PER_SOL),

          new BN(Math.floor(Date.now() / 1000)),

          new BN(Math.floor(Date.now() / 1000) + 86400),
        )
        .accounts({
          creator: creator.publicKey,

          config,

          campaign,

          vault,

          tokenMint: TOKEN_MINT,

          systemProgram: SystemProgram.programId,
        })
        .signers([creator])
        .rpc();

      const creatorAfter = await connection.getBalance(creator.publicKey);

      assert.isAbove(creatorBefore - creatorAfter, LAMPORTS_PER_SOL);

      const campaignAccount = await program.account.campaign.fetch(campaign);

      assert.equal(campaignAccount.campaignId.toString(), "1");

      assert.equal(
        campaignAccount.escrowAmount.toString(),
        LAMPORTS_PER_SOL.toString(),
      );

      const vaultAccount = await program.account.escrowVault.fetch(vault);

      assert.equal(vaultAccount.amount.toString(), LAMPORTS_PER_SOL.toString());
    });

    it("adds campaign sku allocation", async () => {
      const [sku] = skuPda(program.programId, SKU_ID);

      const campaignAccount = await program.account.campaign.fetch(campaign);

      // IMPORTANT:
      // Rust seeds use CURRENT count,
      // not incremented count.

      const currentCampaignSkuCount = Number(campaignAccount.campaignSkuCount);

      const [campaignSku] = campaignSkuPda(
        program.programId,
        campaign,
        currentCampaignSkuCount,
      );

      await program.methods
        .addCampaignSku(5)
        .accounts({
          creator: creator.publicKey,

          config,

          campaign,

          sku,

          campaignSku,

          systemProgram: SystemProgram.programId,
        })
        .signers([creator])
        .rpc();

      const allocation = await program.account.campaignSku.fetch(campaignSku);

      assert.equal(allocation.quantity, 5);

      assert.equal(allocation.allocated, 0);

      assert.equal(allocation.campaignSkuId, currentCampaignSkuCount);
    });

    it("pauses campaign", async () => {
      await program.methods
        .pauseCampaign(true)
        .accounts({
          authority: admin.publicKey,

          config,

          campaign,
        })
        .signers([admin])
        .rpc();

      const campaignAccount = await program.account.campaign.fetch(campaign);

      assert.equal(campaignAccount.paused, true);
    });

    it("unpauses campaign", async () => {
      await program.methods
        .pauseCampaign(false)
        .accounts({
          authority: admin.publicKey,

          config,

          campaign,
        })
        .signers([admin])
        .rpc();

      const campaignAccount = await program.account.campaign.fetch(campaign);

      assert.equal(campaignAccount.paused, false);
    });
  });
});
