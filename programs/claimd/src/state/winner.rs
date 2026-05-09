use anchor_lang::prelude::*;

#[derive(AnchorSerialize, AnchorDeserialize, Clone, PartialEq, Eq, InitSpace)]
pub enum WinnerState {
    Selected,
    Claimed,
    PreparingShipment,
    Shipped,
    Delivered,
    Completed,
    Cancelled,
}

#[account]
#[derive(InitSpace)]
pub struct Winner {
    /// Parent campaign.
    pub campaign: Pubkey,

    /// Winning wallet.
    pub wallet: Pubkey,

    /// Assigned campaign SKU allocation.
    pub campaign_sku: Pubkey,

    /// Current fulfillment state.
    pub state: WinnerState,

    /// Whether user claimed entitlement.
    pub claimed: bool,

    /// Optional shipment tracking hash.
    pub tracking_hash: Option<[u8; 32]>,

    pub selected_at: i64,

    pub claimed_at: Option<i64>,

    pub updated_at: i64,

    pub bump: u8,
}
