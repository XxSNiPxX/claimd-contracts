use anchor_lang::prelude::*;

use crate::constants::{CAMPAIGN_SEED, CONFIG_SEED, VAULT_SEED};

use crate::errors::ClaimdError;

use crate::events::EscrowReleased;

use crate::state::{Campaign, CampaignState, EscrowVault, PlatformConfig};

#[derive(Accounts)]
pub struct ReleaseEscrow<'info> {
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
        constraint = campaign.state == CampaignState::Completed
            @ ClaimdError::CampaignNotFinalized,
        constraint = !campaign.escrow_released
            @ ClaimdError::EscrowAlreadyReleased,
    )]
    pub campaign: Account<'info, Campaign>,

    #[account(
        mut,
        seeds = [
            VAULT_SEED,
            campaign.key().as_ref()
        ],
        bump = vault.bump,
    )]
    pub vault: Account<'info, EscrowVault>,

    /// CHECK:
    /// Verified against config.
    #[account(
        mut,
        address = config.treasury
    )]
    pub treasury: UncheckedAccount<'info>,
}

pub fn handler(ctx: Context<ReleaseEscrow>) -> Result<()> {
    let amount = ctx.accounts.vault.amount;

    require!(amount > 0, ClaimdError::InsufficientEscrowBalance);

    let vault_ai = ctx.accounts.vault.to_account_info();

    let treasury_ai = ctx.accounts.treasury.to_account_info();

    {
        let mut vault_lamports = vault_ai.try_borrow_mut_lamports()?;

        **vault_lamports = vault_lamports
            .checked_sub(amount)
            .ok_or(ClaimdError::MathOverflow)?;
    }

    {
        let mut treasury_lamports = treasury_ai.try_borrow_mut_lamports()?;

        **treasury_lamports = treasury_lamports
            .checked_add(amount)
            .ok_or(ClaimdError::MathOverflow)?;
    }

    {
        let vault = &mut ctx.accounts.vault;

        vault.amount = 0;

        vault.released = true;
    }

    {
        let campaign = &mut ctx.accounts.campaign;

        campaign.escrow_released = true;

        campaign.state = CampaignState::EscrowReleased;
    }

    emit!(EscrowReleased {
        campaign_id: ctx.accounts.campaign.campaign_id,
        treasury: ctx.accounts.config.treasury,
        amount,
        timestamp: Clock::get()?.unix_timestamp,
    });

    Ok(())
}
