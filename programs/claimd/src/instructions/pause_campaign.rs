use anchor_lang::prelude::*;

use crate::constants::{CAMPAIGN_SEED, CONFIG_SEED};

use crate::errors::ClaimdError;

use crate::events::CampaignPaused;

use crate::state::{Campaign, CampaignState, PlatformConfig};

#[derive(Accounts)]
pub struct PauseCampaign<'info> {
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
}

pub fn handler(ctx: Context<PauseCampaign>, paused: bool) -> Result<()> {
    let campaign = &mut ctx.accounts.campaign;

    campaign.paused = paused;

    if paused {
        campaign.state = CampaignState::Paused;
    } else {
        campaign.state = CampaignState::Active;
    }

    emit!(CampaignPaused {
        campaign_id: campaign.campaign_id,
        paused,
        timestamp: Clock::get()?.unix_timestamp,
    });

    Ok(())
}
