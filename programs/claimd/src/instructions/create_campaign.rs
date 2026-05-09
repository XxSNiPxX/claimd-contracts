// programs/claimd/src/instructions/create_campaign.rs

use anchor_lang::prelude::*;

use anchor_lang::system_program::{transfer, Transfer};

use crate::constants::{CAMPAIGN_SEED, CONFIG_SEED, VAULT_SEED};

use crate::errors::ClaimdError;

use crate::events::CampaignCreated;

use crate::state::{Campaign, CampaignState, EscrowVault, PlatformConfig};

#[derive(Accounts)]
pub struct CreateCampaign<'info> {
    #[account(mut)]
    pub creator: Signer<'info>,

    #[account(
        mut,
        seeds = [CONFIG_SEED],
        bump = config.bump,
        constraint =
            !config.paused
            @ ClaimdError::CampaignPaused,
    )]
    pub config: Account<'info, PlatformConfig>,

    #[account(
        init,
        payer = creator,
        space = 8 + Campaign::INIT_SPACE,
        seeds = [
            CAMPAIGN_SEED,
            &(config.campaign_count + 1)
                .to_le_bytes(),
        ],
        bump
    )]
    pub campaign: Account<'info, Campaign>,

    #[account(
        init,
        payer = creator,
        space = 8 + EscrowVault::INIT_SPACE,
        seeds = [
            VAULT_SEED,
            campaign.key().as_ref(),
        ],
        bump
    )]
    pub vault: Account<'info, EscrowVault>,

    /// CHECK:
    /// Stored only as reference.
    pub token_mint: UncheckedAccount<'info>,

    pub system_program: Program<'info, System>,
}

pub fn handler(
    ctx: Context<CreateCampaign>,
    escrow_amount: u64,
    start_ts: i64,
    end_ts: i64,
) -> Result<()> {
    require!(end_ts > start_ts, ClaimdError::InvalidCampaignState);

    let config = &mut ctx.accounts.config;

    // =====================================================
    // Increment campaign counter
    // =====================================================

    config.campaign_count = config
        .campaign_count
        .checked_add(1)
        .ok_or(ClaimdError::MathOverflow)?;

    let campaign_id = config.campaign_count;

    // =====================================================
    // Transfer SOL escrow
    // =====================================================

    transfer(
        CpiContext::new(
            ctx.accounts.system_program.key(),
            Transfer {
                from: ctx.accounts.creator.to_account_info(),

                to: ctx.accounts.vault.to_account_info(),
            },
        ),
        escrow_amount,
    )?;

    let now = Clock::get()?.unix_timestamp;

    // =====================================================
    // Campaign State
    // =====================================================

    let campaign = &mut ctx.accounts.campaign;

    campaign.campaign_id = campaign_id;

    campaign.creator = ctx.accounts.creator.key();

    campaign.token_mint = ctx.accounts.token_mint.key();

    campaign.escrow_amount = escrow_amount;

    campaign.participant_count = 0;

    campaign.winner_count = 0;

    campaign.completed_winner_count = 0;

    campaign.campaign_sku_count = 0;

    campaign.start_ts = start_ts;

    campaign.end_ts = end_ts;

    campaign.finalized = false;

    campaign.escrow_released = false;

    campaign.refunded = false;

    campaign.paused = false;

    campaign.state = CampaignState::Active;

    campaign.created_at = now;

    campaign.bump = ctx.bumps.campaign;

    // =====================================================
    // Vault State
    // =====================================================

    let vault = &mut ctx.accounts.vault;

    vault.campaign = campaign.key();

    vault.amount = escrow_amount;

    vault.released = false;

    vault.refunded = false;

    vault.created_at = now;

    vault.bump = ctx.bumps.vault;

    // =====================================================
    // Event
    // =====================================================

    emit!(CampaignCreated {
        campaign_id,

        creator: campaign.creator,

        token_mint: campaign.token_mint,

        escrow_amount,

        timestamp: now,
    });

    Ok(())
}
