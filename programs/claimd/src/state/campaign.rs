use anchor_lang::prelude::*;

#[derive(AnchorSerialize, AnchorDeserialize, Clone, PartialEq, Eq, InitSpace)]
pub enum CampaignState {
    Draft,
    Active,
    Paused,
    Ended,
    WinnersFinalized,
    FulfillmentInProgress,
    Completed,
    EscrowReleased,
    Cancelled,
    Refunded,
}

#[account]
#[derive(InitSpace)]
pub struct Campaign {
    /// Global campaign id.
    pub campaign_id: u64,

    /// Creator/sponsor funding the campaign.
    pub creator: Pubkey,

    /// Token being tracked for conviction scoring.
    pub token_mint: Pubkey,

    /// Escrowed amount backing fulfillment.
    pub escrow_amount: u64,

    /// Number of joined wallets (offchain tracked, onchain mirrored).
    pub participant_count: u32,

    /// Number of finalized winners.
    pub winner_count: u32,

    /// Number of winners marked completed.
    pub completed_winner_count: u32,

    /// Number of campaign sku allocations attached.
    pub campaign_sku_count: u32,

    /// Campaign active window.
    pub start_ts: i64,
    pub end_ts: i64,

    /// Whether campaign is finalized.
    pub finalized: bool,

    /// Whether escrow has been released.
    pub escrow_released: bool,

    /// Whether escrow was refunded.
    pub refunded: bool,

    /// Whether campaign is paused.
    pub paused: bool,

    /// Campaign lifecycle state.
    pub state: CampaignState,

    pub created_at: i64,

    pub bump: u8,
}
