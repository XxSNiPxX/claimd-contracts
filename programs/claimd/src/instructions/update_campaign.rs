use anchor_lang::prelude::*;

use crate::constants::{CAMPAIGN_SEED, CONFIG_SEED};

use crate::errors::ClaimdError;

use crate::events::CampaignUpdated;

use crate::state::{Campaign, PlatformConfig};

#[derive(Accounts)]
pub struct UpdateCampaign<'info> {
    pub creator: Signer<'info>,

    #[account(
        seeds = [CONFIG_SEED],
        bump = config.bump,
    )]
    pub config: Account<'info, PlatformConfig>,

    #[account(
        mut,
        seeds = [
            CAMPAIGN_SEED,
            &campaign.campaign_id.to_le_bytes()
        ],
        bump = campaign.bump,
        constraint = campaign.creator == creator.key()
            @ ClaimdError::Unauthorized,
        constraint = !campaign.finalized
            @ ClaimdError::CampaignAlreadyFinalized,
    )]
    pub campaign: Account<'info, Campaign>,
}

pub fn handler(
    ctx: Context<UpdateCampaign>,
    new_start_ts: Option<i64>,
    new_end_ts: Option<i64>,
) -> Result<()> {
    let campaign = &mut ctx.accounts.campaign;

    if let Some(start_ts) = new_start_ts {
        campaign.start_ts = start_ts;
    }

    if let Some(end_ts) = new_end_ts {
        require!(
            end_ts > campaign.start_ts,
            ClaimdError::InvalidCampaignState
        );

        campaign.end_ts = end_ts;
    }

    emit!(CampaignUpdated {
        campaign_id: campaign.campaign_id,
        timestamp: Clock::get()?.unix_timestamp,
    });

    Ok(())
}
