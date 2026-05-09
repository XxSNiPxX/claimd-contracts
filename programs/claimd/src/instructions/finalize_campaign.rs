use anchor_lang::prelude::*;

use crate::constants::{CAMPAIGN_SEED, CAMPAIGN_SKU_SEED, CONFIG_SEED, WINNER_SEED};

use crate::errors::ClaimdError;

use crate::events::{CampaignFinalized, WinnerFinalized};

use crate::state::{Campaign, CampaignSku, CampaignState, PlatformConfig, Winner, WinnerState};

#[derive(Accounts)]
pub struct FinalizeCampaign<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,

    #[account(
        seeds = [CONFIG_SEED],
        bump = config.bump,
        has_one = authority @ ClaimdError::NotPlatformAuthority,
    )]
    pub config: Account<'info, PlatformConfig>,

    #[account(
        mut,
        seeds = [
            CAMPAIGN_SEED,
            &campaign.campaign_id.to_le_bytes()
        ],
        bump = campaign.bump,
        constraint = !campaign.finalized
            @ ClaimdError::CampaignAlreadyFinalized,
        constraint = !campaign.refunded
            @ ClaimdError::CampaignAlreadyRefunded,
    )]
    pub campaign: Account<'info, Campaign>,

    #[account(
        mut,
        seeds = [
            CAMPAIGN_SKU_SEED,
            campaign.key().as_ref(),
            &campaign_sku.campaign_sku_id.to_le_bytes()
        ],
        bump = campaign_sku.bump,
    )]
    pub campaign_sku: Account<'info, CampaignSku>,

    /// Winning wallet.
    /// CHECK:
    /// Stored only as identity reference.
    pub winner_wallet: UncheckedAccount<'info>,

    #[account(
        init,
        payer = authority,
        space = 8 + Winner::INIT_SPACE,
        seeds = [
            WINNER_SEED,
            campaign.key().as_ref(),
            winner_wallet.key().as_ref()
        ],
        bump
    )]
    pub winner: Account<'info, Winner>,

    pub system_program: Program<'info, System>,
}

pub fn handler(ctx: Context<FinalizeCampaign>) -> Result<()> {
    let now = Clock::get()?.unix_timestamp;

    let campaign = &mut ctx.accounts.campaign;

    require!(
        campaign_sku_has_capacity(&ctx.accounts.campaign_sku),
        ClaimdError::InvalidSkuQuantity
    );

    // =====================================================
    // Allocate winner slot
    // =====================================================

    campaign.winner_count = campaign
        .winner_count
        .checked_add(1)
        .ok_or(ClaimdError::MathOverflow)?;

    ctx.accounts.campaign_sku.allocated = ctx
        .accounts
        .campaign_sku
        .allocated
        .checked_add(1)
        .ok_or(ClaimdError::MathOverflow)?;

    // =====================================================
    // Winner PDA
    // =====================================================

    let winner = &mut ctx.accounts.winner;

    winner.campaign = campaign.key();

    winner.wallet = ctx.accounts.winner_wallet.key();

    winner.campaign_sku = ctx.accounts.campaign_sku.key();

    winner.state = WinnerState::Selected;

    winner.claimed = false;

    winner.tracking_hash = None;

    winner.selected_at = now;

    winner.claimed_at = None;

    winner.updated_at = now;

    winner.bump = ctx.bumps.winner;

    emit!(WinnerFinalized {
        campaign_id: campaign.campaign_id,
        wallet: winner.wallet,
        campaign_sku_id: ctx.accounts.campaign_sku.campaign_sku_id,
        timestamp: now,
    });

    Ok(())
}

fn campaign_sku_has_capacity(campaign_sku: &Account<CampaignSku>) -> bool {
    campaign_sku.allocated < campaign_sku.quantity
}
