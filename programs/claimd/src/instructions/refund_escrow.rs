use anchor_lang::prelude::*;

use crate::constants::{CAMPAIGN_SEED, CONFIG_SEED, VAULT_SEED};

use crate::errors::ClaimdError;

use crate::events::EscrowRefunded;

use crate::state::{Campaign, CampaignState, EscrowVault, PlatformConfig};

#[derive(Accounts)]
pub struct RefundEscrow<'info> {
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
        constraint = !campaign.escrow_released
            @ ClaimdError::EscrowAlreadyReleased,
        constraint = !campaign.refunded
            @ ClaimdError::CampaignAlreadyRefunded,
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
    /// Must equal creator.
    #[account(
        mut,
        address = campaign.creator
    )]
    pub creator: UncheckedAccount<'info>,
}

pub fn handler(ctx: Context<RefundEscrow>) -> Result<()> {
    require!(
        ctx.accounts.campaign.state != CampaignState::Completed,
        ClaimdError::CampaignCompleted
    );

    let amount = ctx.accounts.vault.amount;

    require!(amount > 0, ClaimdError::InsufficientEscrowBalance);

    let vault_ai = ctx.accounts.vault.to_account_info();

    let creator_ai = ctx.accounts.creator.to_account_info();

    {
        let mut vault_lamports = vault_ai.try_borrow_mut_lamports()?;

        **vault_lamports = vault_lamports
            .checked_sub(amount)
            .ok_or(ClaimdError::MathOverflow)?;
    }

    {
        let mut creator_lamports = creator_ai.try_borrow_mut_lamports()?;

        **creator_lamports = creator_lamports
            .checked_add(amount)
            .ok_or(ClaimdError::MathOverflow)?;
    }

    {
        let vault = &mut ctx.accounts.vault;

        vault.amount = 0;

        vault.refunded = true;
    }

    {
        let campaign = &mut ctx.accounts.campaign;

        campaign.refunded = true;

        campaign.state = CampaignState::Refunded;
    }

    emit!(EscrowRefunded {
        campaign_id: ctx.accounts.campaign.campaign_id,
        creator: ctx.accounts.campaign.creator,
        amount,
        timestamp: Clock::get()?.unix_timestamp,
    });

    Ok(())
}
