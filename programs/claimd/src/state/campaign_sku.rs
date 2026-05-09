use anchor_lang::prelude::*;

#[account]
#[derive(InitSpace)]
pub struct CampaignSku {
    /// Parent campaign.
    pub campaign: Pubkey,

    /// Global SKU reference.
    pub sku: Pubkey,

    /// Campaign-local allocation id.
    pub campaign_sku_id: u64,

    /// Number allocated to campaign.
    pub quantity: u32,

    /// Number already assigned to winners.
    pub allocated: u32,

    pub created_at: i64,

    pub bump: u8,
}
