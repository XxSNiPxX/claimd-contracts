use anchor_lang::prelude::*;

/// Per-NFT escrow vault. Holds either:
///   - Native SOL (above the rent-exempt minimum) when `is_sol = true`
///   - The authority over an associated token account holding USDC
///     when `is_sol = false`
///
/// PDA seeds: `["vault", mint]`
///
/// We keep one vault per mint (as opposed to a single big vault per
/// drop) because:
///   1. Refunds need to operate on a per-NFT basis without affecting
///      other purchasers' funds.
///   2. The vault doubles as a signer-PDA for transferring USDC out
///      of its associated token account at release/refund time.
#[account]
#[derive(InitSpace)]
pub struct EscrowVault {
    pub mint: Pubkey,
    pub amount: u64,
    pub is_sol: bool,
    pub bump: u8,
}
