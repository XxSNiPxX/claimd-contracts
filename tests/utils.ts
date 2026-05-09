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

// =====================================================
// PDA Seeds
// =====================================================

export const CONFIG_SEED = Buffer.from("config");

export const SKU_SEED = Buffer.from("sku");

export const CAMPAIGN_SEED = Buffer.from("campaign");

export const CAMPAIGN_SKU_SEED = Buffer.from("campaign_sku");

export const WINNER_SEED = Buffer.from("winner");

export const VAULT_SEED = Buffer.from("vault");

// =====================================================
// PDA Helpers
// =====================================================

export function configPda(programId: PublicKey): [PublicKey, number] {
  return PublicKey.findProgramAddressSync([CONFIG_SEED], programId);
}

export function skuPda(programId: PublicKey, skuId: BN): [PublicKey, number] {
  return PublicKey.findProgramAddressSync(
    [SKU_SEED, skuId.toArrayLike(Buffer, "le", 8)],
    programId,
  );
}

export function campaignPda(
  programId: PublicKey,
  campaignId: BN,
): [PublicKey, number] {
  return PublicKey.findProgramAddressSync(
    [CAMPAIGN_SEED, campaignId.toArrayLike(Buffer, "le", 8)],
    programId,
  );
}

// =====================================================
// Campaign SKU PDA
// MUST MATCH RUST EXACTLY
// Rust uses u32::to_le_bytes()
// =====================================================

export function campaignSkuPda(
  programId: PublicKey,
  campaign: PublicKey,
  campaignSkuId: number,
): [PublicKey, number] {
  const idBuffer = Buffer.alloc(4);

  idBuffer.writeUInt32LE(campaignSkuId, 0);

  return PublicKey.findProgramAddressSync(
    [CAMPAIGN_SKU_SEED, campaign.toBuffer(), idBuffer],
    programId,
  );
}

export function vaultPda(
  programId: PublicKey,
  campaign: PublicKey,
): [PublicKey, number] {
  return PublicKey.findProgramAddressSync(
    [VAULT_SEED, campaign.toBuffer()],
    programId,
  );
}

export function winnerPda(
  programId: PublicKey,
  campaign: PublicKey,
  wallet: PublicKey,
): [PublicKey, number] {
  return PublicKey.findProgramAddressSync(
    [WINNER_SEED, campaign.toBuffer(), wallet.toBuffer()],
    programId,
  );
}

// =====================================================
// SOL Helpers
// =====================================================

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

// =====================================================
// ATA Helpers
// =====================================================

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
