//! Events emitted by the program. Anchor encodes these via the
//! `emit!()` macro so off-chain indexers (e.g., Helius webhooks) can
//! consume the lifecycle of every NFT without having to diff account
//! state across slots.

use anchor_lang::prelude::*;

#[event]
pub struct PlatformInitialized {
    pub authority: Pubkey,
    pub treasury: Pubkey,
    pub usdc_mint: Pubkey,
    pub timestamp: i64,
}

#[event]
pub struct DropCreated {
    pub drop_id: u64,
    pub name: String,
    pub price_usdc: u64,
    pub price_sol: u64,
    pub max_supply: u64,
    pub timestamp: i64,
}

#[event]
pub struct DropUpdated {
    pub drop_id: u64,
    pub price_usdc: u64,
    pub price_sol: u64,
    pub max_supply: u64,
    pub timestamp: i64,
}

#[event]
pub struct DropPaused {
    pub drop_id: u64,
    pub paused: bool,
    pub timestamp: i64,
}

#[event]
pub struct PurchaseCompleted {
    pub drop_id: u64,
    pub mint: Pubkey,
    pub purchaser: Pubkey,
    pub amount: u64,
    pub is_sol: bool,
    pub timestamp: i64,
}

#[event]
pub struct GiftDelegationCreated {
    pub mint: Pubkey,
    pub delegator: Pubkey,
    pub recipient: Pubkey,
    pub expires_at: Option<i64>,
    pub timestamp: i64,
}

#[event]
pub struct GiftDelegationRevoked {
    pub mint: Pubkey,
    pub delegator: Pubkey,
    pub recipient: Pubkey,
    pub timestamp: i64,
}

#[event]
pub struct GiftClaimed {
    pub mint: Pubkey,
    pub delegator: Pubkey,
    pub recipient: Pubkey,
    pub timestamp: i64,
}

#[event]
pub struct NftRedeemed {
    pub mint: Pubkey,
    pub redeemed_by: Pubkey,
    pub original_purchaser: Pubkey,
    pub via_delegation: bool,
    pub timestamp: i64,
}

#[event]
pub struct DeliveryConfirmed {
    pub mint: Pubkey,
    pub timestamp: i64,
}

#[event]
pub struct EscrowReleased {
    pub mint: Pubkey,
    pub treasury: Pubkey,
    pub amount: u64,
    pub is_sol: bool,
    pub timestamp: i64,
}

#[event]
pub struct EscrowRefunded {
    pub mint: Pubkey,
    pub original_purchaser: Pubkey,
    pub amount: u64,
    pub is_sol: bool,
    pub timestamp: i64,
}
