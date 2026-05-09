use anchor_lang::prelude::*;

use crate::constants::{CAMPAIGN_SEED, CONFIG_SEED, WINNER_SEED};

use crate::errors::ClaimdError;

use crate::state::{Campaign, CampaignState, PlatformConfig, Winner, WinnerState};

#[derive(Accounts)]
pub struct ConfirmDelivery<'info> {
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
    )]
    pub campaign: Account<'info, Campaign>,

    #[account(
        mut,
        seeds = [
            WINNER_SEED,
            campaign.key().as_ref(),
            winner.wallet.as_ref()
        ],
        bump = winner.bump,
    )]
    pub winner: Account<'info, Winner>,
}

pub fn handler(ctx: Context<ConfirmDelivery>) -> Result<()> {
    let winner = &mut ctx.accounts.winner;

    require!(
        winner.state == WinnerState::Delivered,
        ClaimdError::InvalidWinnerState
    );

    winner.state = WinnerState::Completed;

    winner.updated_at = Clock::get()?.unix_timestamp;

    let campaign = &mut ctx.accounts.campaign;

    campaign.completed_winner_count = campaign
        .completed_winner_count
        .checked_add(1)
        .ok_or(ClaimdError::MathOverflow)?;

    if campaign.completed_winner_count >= campaign.winner_count {
        campaign.state = CampaignState::Completed;
    }

    Ok(())
}
