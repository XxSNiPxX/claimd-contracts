import * as anchor from "@coral-xyz/anchor";

import { Program, BN } from "@coral-xyz/anchor";

import { Claimd } from "../target/types/claimd";

import { Keypair, SystemProgram } from "@solana/web3.js";

import { assert } from "chai";

describe("seed-10-drops", () => {
  const provider = anchor.AnchorProvider.env();

  provider.opts.commitment = "confirmed";
  provider.opts.preflightCommitment = "confirmed";

  anchor.setProvider(provider);

  const program = anchor.workspace.Claimd as Program<Claimd>;

  const admin = Keypair.generate();
  const treasury = Keypair.generate();

  const [config] = anchor.web3.PublicKey.findProgramAddressSync(
    [Buffer.from("config")],
    program.programId,
  );

  before(async () => {
    const sig1 = await provider.connection.requestAirdrop(
      admin.publicKey,
      10 * anchor.web3.LAMPORTS_PER_SOL,
    );

    await provider.connection.confirmTransaction(sig1);

    const sig2 = await provider.connection.requestAirdrop(
      treasury.publicKey,
      10 * anchor.web3.LAMPORTS_PER_SOL,
    );

    await provider.connection.confirmTransaction(sig2);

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

      console.log("platform initialized");
    } catch (e) {
      console.log("platform already exists");
    }
  });

  it("creates 10 drops", async () => {
    for (let i = 1; i <= 10; i++) {
      const dropId = new BN(i);

      const [drop] = anchor.web3.PublicKey.findProgramAddressSync(
        [Buffer.from("drop"), dropId.toArrayLike(Buffer, "le", 8)],
        program.programId,
      );

      try {
        await program.methods
          .createDrop(
            dropId,
            `Drop #${i}`,
            `https://example.com/drop/${i}.json`,
            new BN(0),
            new BN(anchor.web3.LAMPORTS_PER_SOL / 10),
            new BN(100),
          )
          .accounts({
            authority: admin.publicKey,
            config,
            drop,
            systemProgram: SystemProgram.programId,
          })
          .signers([admin])
          .rpc();

        console.log(`created drop ${i}`);
      } catch (e) {
        console.log(`drop ${i} already exists`);
      }

      const d = await program.account.drop.fetch(drop);

      assert.equal(d.dropId.toString(), dropId.toString());

      console.log({
        drop_id: d.dropId.toString(),
        minted: d.minted.toString(),
        max_supply: d.maxSupply.toString(),
        active: d.active,
      });
    }
  });
});
