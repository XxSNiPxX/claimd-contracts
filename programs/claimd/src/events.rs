use anchor_lang::prelude::*;

// =========================================================
// Platform
// =========================================================

#[event]
pub struct PlatformInitialized {
    pub authority: Pubkey,
    pub treasury: Pubkey,
    pub timestamp: i64,
}

// =========================================================
// SKU
// =========================================================

#[event]
pub struct SkuCreated {
    pub sku_id: u64,
    pub title: String,
    pub timestamp: i64,
}

#[event]
pub struct SkuUpdated {
    pub sku_id: u64,
    pub timestamp: i64,
}

// =========================================================
// Campaign
// =========================================================

#[event]
pub struct CampaignCreated {
    pub campaign_id: u64,
    pub creator: Pubkey,
    pub token_mint: Pubkey,
    pub escrow_amount: u64,
    pub timestamp: i64,
}

#[event]
pub struct CampaignUpdated {
    pub campaign_id: u64,
    pub timestamp: i64,
}

#[event]
pub struct CampaignPaused {
    pub campaign_id: u64,
    pub paused: bool,
    pub timestamp: i64,
}

#[event]
pub struct CampaignSkuAdded {
    pub campaign_id: u64,
    pub sku_id: u64,
    pub quantity: u32,
    pub timestamp: i64,
}

#[event]
pub struct CampaignFinalized {
    pub campaign_id: u64,
    pub winner_count: u32,
    pub timestamp: i64,
}

// =========================================================
// Winner
// =========================================================

#[event]
pub struct WinnerFinalized {
    pub campaign_id: u64,
    pub wallet: Pubkey,
    pub campaign_sku_id: u64,
    pub timestamp: i64,
}

#[event]
pub struct RewardClaimed {
    pub campaign_id: u64,
    pub wallet: Pubkey,
    pub timestamp: i64,
}

#[event]
pub struct WinnerStateUpdated {
    pub campaign_id: u64,
    pub wallet: Pubkey,
    pub timestamp: i64,
}

// =========================================================
// Escrow
// =========================================================

#[event]
pub struct EscrowReleased {
    pub campaign_id: u64,
    pub treasury: Pubkey,
    pub amount: u64,
    pub timestamp: i64,
}

#[event]
pub struct EscrowRefunded {
    pub campaign_id: u64,
    pub creator: Pubkey,
    pub amount: u64,
    pub timestamp: i64,
}
