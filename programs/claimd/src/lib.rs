use anchor_lang::prelude::*;

pub mod constants;
pub mod errors;
pub mod events;

pub mod instructions;
pub mod state;

use instructions::*;

declare_id!("CGrHrSwM9tinRCQkrZpDkpeBYTc82vp5jDqNYU88sN4F");

#[program]
pub mod claimd {
    use super::*;

    // =====================================================
    // Platform
    // =====================================================

    pub fn initialize_platform(ctx: Context<InitializePlatform>) -> Result<()> {
        instructions::initialize_platform::handler(ctx)
    }

    // =====================================================
    // SKU
    // =====================================================

    pub fn create_sku(
        ctx: Context<CreateSku>,
        title: String,
        description: String,
        image_uri: String,
    ) -> Result<()> {
        instructions::create_sku::handler(ctx, title, description, image_uri)
    }

    pub fn update_sku(
        ctx: Context<UpdateSku>,
        new_title: Option<String>,
        new_description: Option<String>,
        new_image_uri: Option<String>,
        new_active: Option<bool>,
    ) -> Result<()> {
        instructions::update_sku::handler(
            ctx,
            new_title,
            new_description,
            new_image_uri,
            new_active,
        )
    }

    // =====================================================
    // Campaign
    // =====================================================

    pub fn create_campaign(
        ctx: Context<CreateCampaign>,
        escrow_amount: u64,
        start_ts: i64,
        end_ts: i64,
    ) -> Result<()> {
        instructions::create_campaign::handler(ctx, escrow_amount, start_ts, end_ts)
    }

    pub fn update_campaign(
        ctx: Context<UpdateCampaign>,
        new_start_ts: Option<i64>,
        new_end_ts: Option<i64>,
    ) -> Result<()> {
        instructions::update_campaign::handler(ctx, new_start_ts, new_end_ts)
    }

    pub fn pause_campaign(ctx: Context<PauseCampaign>, paused: bool) -> Result<()> {
        instructions::pause_campaign::handler(ctx, paused)
    }

    // =====================================================
    // Campaign SKU
    // =====================================================

    pub fn add_campaign_sku(ctx: Context<AddCampaignSku>, quantity: u32) -> Result<()> {
        instructions::add_campaign_sku::handler(ctx, quantity)
    }

    // =====================================================
    // Finalization
    // =====================================================

    pub fn finalize_campaign(ctx: Context<FinalizeCampaign>) -> Result<()> {
        instructions::finalize_campaign::handler(ctx)
    }

    // =====================================================
    // Winner Lifecycle
    // =====================================================

    pub fn claim_reward(ctx: Context<ClaimReward>) -> Result<()> {
        instructions::claim_reward::handler(ctx)
    }

    pub fn update_winner_state(
        ctx: Context<UpdateWinnerState>,
        new_state: state::WinnerState,
        tracking_hash: Option<[u8; 32]>,
    ) -> Result<()> {
        instructions::update_winner_state::handler(ctx, new_state, tracking_hash)
    }

    pub fn confirm_delivery(ctx: Context<ConfirmDelivery>) -> Result<()> {
        instructions::confirm_delivery::handler(ctx)
    }

    // =====================================================
    // Escrow
    // =====================================================

    pub fn release_escrow(ctx: Context<ReleaseEscrow>) -> Result<()> {
        instructions::release_escrow::handler(ctx)
    }

    pub fn refund_escrow(ctx: Context<RefundEscrow>) -> Result<()> {
        instructions::refund_escrow::handler(ctx)
    }
}
