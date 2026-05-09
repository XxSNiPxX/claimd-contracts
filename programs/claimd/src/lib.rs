//! claimd — Physical-item redemption NFT platform.
//!
//! Each NFT issued by this program is a "shipment entitlement":
//! the holder (or a delegated gift recipient) can redeem it for a
//! physical item, and the purchase price is held in an on-chain
//! escrow vault until the admin (acting as a fulfillment oracle)
//! confirms delivery and releases funds to the treasury, or refunds
//! the original purchaser.
//!
//! Architecture summary:
//!   - PlatformConfig PDA          ["config"]
//!   - Drop PDA                    ["drop", drop_id_le_bytes]
//!   - Redemption PDA              ["redemption", mint]
//!   - EscrowVault PDA             ["vault", mint]
//!   - GiftDelegation PDA          ["gift", mint]
//!
//! Security assumptions:
//!   - The admin (PlatformConfig.authority) is trusted to honestly
//!     mark `delivery_confirmed` and to choose between releasing
//!     funds to the treasury or refunding the original purchaser.
//!   - Refund destination is locked to `original_purchaser` — even
//!     if the NFT has been transferred, the purchaser owns the
//!     refund right.
//!   - Once `redeemed = true`, the NFT is permanently frozen via
//!     the SPL Token-2022 freeze authority that the program holds
//!     (the Redemption PDA itself), so no further transfers occur.
//!   - During an active gift delegation, the same freeze is applied
//!     so the underlying NFT cannot move while a recipient holds a
//!     pending claim. Revoking the delegation thaws the account.

use anchor_lang::prelude::*;

pub mod constants;
pub mod errors;
pub mod events;
pub mod instructions;
pub mod state;

use instructions::*;

// NOTE: Replace this with your real program ID after running
//   `anchor keys list`
// (it generates a keypair under target/deploy/claimd-keypair.json).
declare_id!("CGrHrSwM9tinRCQkrZpDkpeBYTc82vp5jDqNYU88sN4F");

#[program]
pub mod claimd {
    use super::*;

    // -----------------------------------------------------------------
    // Admin / platform setup
    // -----------------------------------------------------------------

    pub fn initialize_platform(ctx: Context<InitializePlatform>) -> Result<()> {
        instructions::initialize_platform::handler(ctx)
    }

    pub fn create_drop(
        ctx: Context<CreateDrop>,
        drop_id: u64,
        name: String,
        metadata_uri: String,
        price_usdc: u64,
        price_sol: u64,
        max_supply: u64,
    ) -> Result<()> {
        instructions::create_drop::handler(
            ctx,
            drop_id,
            name,
            metadata_uri,
            price_usdc,
            price_sol,
            max_supply,
        )
    }

    pub fn update_drop(
        ctx: Context<UpdateDrop>,
        new_price_usdc: Option<u64>,
        new_price_sol: Option<u64>,
        new_metadata_uri: Option<String>,
        new_max_supply: Option<u64>,
    ) -> Result<()> {
        instructions::update_drop::handler(
            ctx,
            new_price_usdc,
            new_price_sol,
            new_metadata_uri,
            new_max_supply,
        )
    }

    pub fn pause_drop(ctx: Context<PauseDrop>, paused: bool) -> Result<()> {
        instructions::pause_drop::handler(ctx, paused)
    }

    // -----------------------------------------------------------------
    // Purchases
    // -----------------------------------------------------------------

    pub fn purchase_drop_sol(ctx: Context<PurchaseDropSol>) -> Result<()> {
        instructions::purchase_drop_sol::handler(ctx)
    }

    // -----------------------------------------------------------------
    // Gift delegation
    // -----------------------------------------------------------------

    pub fn create_gift_delegation(
        ctx: Context<CreateGiftDelegation>,
        recipient: Pubkey,
        expires_at: Option<i64>,
    ) -> Result<()> {
        instructions::create_gift_delegation::handler(ctx, recipient, expires_at)
    }

    pub fn revoke_gift_delegation(ctx: Context<RevokeGiftDelegation>) -> Result<()> {
        instructions::revoke_gift_delegation::handler(ctx)
    }

    pub fn claim_gift(ctx: Context<ClaimGift>) -> Result<()> {
        instructions::claim_gift::handler(ctx)
    }

    // -----------------------------------------------------------------
    // Redemption + fulfillment lifecycle
    // -----------------------------------------------------------------

    pub fn redeem_nft(ctx: Context<RedeemNft>) -> Result<()> {
        instructions::redeem_nft::handler(ctx)
    }

    pub fn confirm_delivery(ctx: Context<ConfirmDelivery>) -> Result<()> {
        instructions::confirm_delivery::handler(ctx)
    }

    pub fn release_escrow(ctx: Context<ReleaseEscrow>) -> Result<()> {
        instructions::release_escrow::handler(ctx)
    }

    pub fn refund_escrow(ctx: Context<RefundEscrow>) -> Result<()> {
        instructions::refund_escrow::handler(ctx)
    }
}
