// tests/utils.ts

import { BN } from "@coral-xyz/anchor";

import {
  ASSOCIATED_TOKEN_PROGRAM_ID,
  TOKEN_2022_PROGRAM_ID,
  createAssociatedTokenAccountIdempotentInstruction,
  getAssociatedTokenAddressSync,
} from "@solana/spl-token";

import {
  Connection,
  Keypair,
  LAMPORTS_PER_SOL,
  PublicKey,
  Transaction,
} from "@solana/web3.js";

export const CONFIG_SEED = Buffer.from("config");
export const DROP_SEED = Buffer.from("drop");
export const REDEMPTION_SEED = Buffer.from("redemption");
export const VAULT_SEED = Buffer.from("vault");
export const GIFT_SEED = Buffer.from("gift");

export function configPda(programId: PublicKey): [PublicKey, number] {
  return PublicKey.findProgramAddressSync([CONFIG_SEED], programId);
}

export function dropPda(programId: PublicKey, dropId: BN): [PublicKey, number] {
  return PublicKey.findProgramAddressSync(
    [DROP_SEED, dropId.toArrayLike(Buffer, "le", 8)],
    programId,
  );
}

export function redemptionPda(
  programId: PublicKey,
  mint: PublicKey,
): [PublicKey, number] {
  return PublicKey.findProgramAddressSync(
    [REDEMPTION_SEED, mint.toBuffer()],
    programId,
  );
}

export function vaultPda(
  programId: PublicKey,
  mint: PublicKey,
): [PublicKey, number] {
  return PublicKey.findProgramAddressSync(
    [VAULT_SEED, mint.toBuffer()],
    programId,
  );
}

export function giftPda(
  programId: PublicKey,
  mint: PublicKey,
): [PublicKey, number] {
  return PublicKey.findProgramAddressSync(
    [GIFT_SEED, mint.toBuffer()],
    programId,
  );
}

export async function airdrop(
  connection: Connection,
  pubkey: PublicKey,
  sol = 5,
): Promise<void> {
  const sig = await connection.requestAirdrop(pubkey, sol * LAMPORTS_PER_SOL);

  const latest = await connection.getLatestBlockhash();

  await connection.confirmTransaction(
    {
      signature: sig,
      blockhash: latest.blockhash,
      lastValidBlockHeight: latest.lastValidBlockHeight,
    },
    "confirmed",
  );
}

function defaultAllowOwnerOffCurve(owner: PublicKey): boolean {
  return !PublicKey.isOnCurve(owner.toBytes());
}

export function ata2022(
  mint: PublicKey,
  owner: PublicKey,
  allowOwnerOffCurve = defaultAllowOwnerOffCurve(owner),
): PublicKey {
  return getAssociatedTokenAddressSync(
    mint,
    owner,
    allowOwnerOffCurve,
    TOKEN_2022_PROGRAM_ID,
    ASSOCIATED_TOKEN_PROGRAM_ID,
  );
}

export async function ensureAta2022(
  connection: Connection,
  payer: Keypair,
  mint: PublicKey,
  owner: PublicKey,
  allowOwnerOffCurve = defaultAllowOwnerOffCurve(owner),
): Promise<PublicKey> {
  const ata = ata2022(mint, owner, allowOwnerOffCurve);

  const existing = await connection.getAccountInfo(ata);

  if (existing) {
    return ata;
  }

  const ix = createAssociatedTokenAccountIdempotentInstruction(
    payer.publicKey,
    ata,
    owner,
    mint,
    TOKEN_2022_PROGRAM_ID,
    ASSOCIATED_TOKEN_PROGRAM_ID,
  );

  const tx = new Transaction().add(ix);

  const latest = await connection.getLatestBlockhash();

  tx.feePayer = payer.publicKey;
  tx.recentBlockhash = latest.blockhash;

  const sig = await connection.sendTransaction(tx, [payer]);

  await connection.confirmTransaction(
    {
      signature: sig,
      blockhash: latest.blockhash,
      lastValidBlockHeight: latest.lastValidBlockHeight,
    },
    "confirmed",
  );

  return ata;
}
