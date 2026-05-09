use anchor_lang::prelude::*;

use crate::constants::{CAMPAIGN_SEED, CONFIG_SEED, WINNER_SEED};

use crate::errors::ClaimdError;

use crate::events::WinnerStateUpdated;

use crate::state::{Campaign, CampaignState, PlatformConfig, Winner, WinnerState};

#[derive(Accounts)]
pub struct UpdateWinnerState<'info> {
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

pub fn handler(
    ctx: Context<UpdateWinnerState>,
    new_state: WinnerState,
    tracking_hash: Option<[u8; 32]>,
) -> Result<()> {
    validate_transition(&ctx.accounts.winner.state, &new_state)?;

    let now = Clock::get()?.unix_timestamp;

    let winner = &mut ctx.accounts.winner;

    winner.state = new_state.clone();

    if let Some(hash) = tracking_hash {
        winner.tracking_hash = Some(hash);
    }

    winner.updated_at = now;

    // =====================================================
    // Completion tracking
    // =====================================================

    if new_state == WinnerState::Completed {
        let campaign = &mut ctx.accounts.campaign;

        campaign.completed_winner_count = campaign
            .completed_winner_count
            .checked_add(1)
            .ok_or(ClaimdError::MathOverflow)?;

        if campaign.completed_winner_count >= campaign.winner_count {
            campaign.state = CampaignState::Completed;
        }
    }

    emit!(WinnerStateUpdated {
        campaign_id: ctx.accounts.campaign.campaign_id,
        wallet: winner.wallet,
        timestamp: now,
    });

    Ok(())
}

fn validate_transition(current: &WinnerState, next: &WinnerState) -> Result<()> {
    match (current, next) {
        (WinnerState::Selected, WinnerState::Claimed)
        | (WinnerState::Claimed, WinnerState::PreparingShipment)
        | (WinnerState::PreparingShipment, WinnerState::Shipped)
        | (WinnerState::Shipped, WinnerState::Delivered)
        | (WinnerState::Delivered, WinnerState::Completed) => Ok(()),

        _ => err!(ClaimdError::InvalidWinnerState),
    }
}
