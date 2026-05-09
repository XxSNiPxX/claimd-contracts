use anchor_lang::prelude::*;

#[account]
#[derive(InitSpace)]
pub struct PlatformConfig {
    /// Claimd admin authority.
    pub authority: Pubkey,

    /// Treasury wallet receiving released escrow funds.
    pub treasury: Pubkey,

    /// Global monotonically increasing campaign id.
    pub campaign_count: u64,

    /// Global monotonically increasing SKU id.
    pub sku_count: u64,

    /// Emergency protocol pause.
    pub paused: bool,

    pub bump: u8,
}
