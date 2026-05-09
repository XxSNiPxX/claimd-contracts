use anchor_lang::prelude::*;
use crate::constants::{MAX_NAME_LEN, MAX_URI_LEN};

/// A "drop" is a sellable product run — e.g. a monthly mystery box,
/// a limited apparel item, etc. One Drop PDA -> many NFTs minted.
///
/// PDA seeds: `["drop", drop_id_le_bytes]`
///
/// `drop_id` is supplied by the admin at creation time so the same
/// drop can be referenced from off-chain databases by a stable u64
/// (rather than the PDA pubkey).
#[account]
#[derive(InitSpace)]
pub struct Drop {
    pub drop_id: u64,

    /// Authority that created this drop (snapshot of platform admin
    /// at creation time). The current platform authority is what's
    /// actually checked for mutations — this field is informational.
    pub authority: Pubkey,

    #[max_len(MAX_NAME_LEN)]
    pub name: String,

    #[max_len(MAX_URI_LEN)]
    pub metadata_uri: String,

    /// Price in USDC base units (6 decimals).
    pub price_usdc: u64,

    /// Price in lamports (1 SOL = 1_000_000_000 lamports).
    pub price_sol: u64,

    /// Maximum NFTs that can be minted from this drop.
    pub max_supply: u64,

    /// Number of NFTs minted so far.
    pub minted: u64,

    /// Whether the drop is open for purchases. Toggling this is
    /// cheaper than updating the drop and is useful for emergency
    /// pauses without having to rewrite price/metadata.
    pub active: bool,

    pub created_at: i64,

    pub bump: u8,
}

impl Drop {
    /// True iff there is at least one slot left and the drop is active.
    pub fn is_purchasable(&self) -> bool {
        self.active && self.minted < self.max_supply
    }
}
