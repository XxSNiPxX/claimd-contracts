use anchor_lang::prelude::*;

#[account]
#[derive(InitSpace)]
pub struct EscrowVault {
    /// Parent campaign.
    pub campaign: Pubkey,

    /// Escrowed amount.
    pub amount: u64,

    /// True if escrow released.
    pub released: bool,

    /// True if escrow refunded.
    pub refunded: bool,

    pub created_at: i64,

    pub bump: u8,
}
