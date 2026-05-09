use anchor_lang::prelude::*;

use crate::constants::{CAMPAIGN_SEED, WINNER_SEED};

use crate::errors::ClaimdError;

use crate::events::RewardClaimed;

use crate::state::{Campaign, CampaignState, Winner, WinnerState};

#[derive(Accounts)]
pub struct ClaimReward<'info> {
    #[account(mut)]
    pub winner_wallet: Signer<'info>,

    #[account(
        seeds = [
            CAMPAIGN_SEED,
            &campaign.campaign_id.to_le_bytes()
        ],
        bump = campaign.bump,
        constraint = campaign.finalized
            @ ClaimdError::CampaignNotFinalized,
    )]
    pub campaign: Account<'info, Campaign>,

    #[account(
        mut,
        seeds = [
            WINNER_SEED,
            campaign.key().as_ref(),
            winner_wallet.key().as_ref()
        ],
        bump = winner.bump,
        constraint = !winner.claimed
            @ ClaimdError::RewardAlreadyClaimed,
    )]
    pub winner: Account<'info, Winner>,
}

pub fn handler(ctx: Context<ClaimReward>) -> Result<()> {
    let now = Clock::get()?.unix_timestamp;

    let winner = &mut ctx.accounts.winner;

    winner.claimed = true;

    winner.claimed_at = Some(now);

    winner.updated_at = now;

    winner.state = WinnerState::Claimed;

    let campaign = &mut ctx.accounts.campaign;

    campaign.state = CampaignState::FulfillmentInProgress;

    emit!(RewardClaimed {
        campaign_id: campaign.campaign_id,
        wallet: winner.wallet,
        timestamp: now,
    });

    Ok(())
}
