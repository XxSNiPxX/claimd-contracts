use anchor_lang::prelude::*;

use crate::constants::{CONFIG_SEED, REDEMPTION_SEED, VAULT_SEED};
use crate::errors::ClaimdError;
use crate::events::EscrowReleased;
use crate::state::{EscrowVault, PlatformConfig, Redemption};

#[derive(Accounts)]
pub struct ReleaseEscrow<'info> {
    pub authority: Signer<'info>,

    #[account(
        seeds = [CONFIG_SEED],
        bump = config.bump,
        has_one = authority @ ClaimdError::NotPlatformAuthority,
    )]
    pub config: Account<'info, PlatformConfig>,

    #[account(
        mut,
        seeds = [REDEMPTION_SEED, redemption.mint.as_ref()],
        bump = redemption.bump,
        constraint = redemption.delivery_confirmed @ ClaimdError::DeliveryNotConfirmed,
        constraint = !redemption.escrow_released @ ClaimdError::EscrowAlreadyReleased,
        constraint = !redemption.refunded @ ClaimdError::EscrowAlreadyRefunded,
    )]
    pub redemption: Account<'info, Redemption>,

    #[account(
        mut,
        seeds = [VAULT_SEED, vault.mint.as_ref()],
        bump = vault.bump,
        constraint = vault.mint == redemption.mint @ ClaimdError::MintMismatch,
    )]
    pub vault: Account<'info, EscrowVault>,

    /// CHECK:
    /// Safe because identity is constrained against `config.treasury`.
    #[account(mut, address = config.treasury)]
    pub treasury: UncheckedAccount<'info>,
}

pub fn handler(ctx: Context<ReleaseEscrow>) -> Result<()> {
    let now = Clock::get()?.unix_timestamp;
    let amount = ctx.accounts.redemption.payment_amount;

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
        let redemption = &mut ctx.accounts.redemption;
        redemption.escrow_released = true;
    }

    {
        let vault = &mut ctx.accounts.vault;
        vault.amount = 0;
    }

    emit!(EscrowReleased {
        mint: ctx.accounts.redemption.mint,
        treasury: ctx.accounts.config.treasury,
        amount,
        is_sol: true,
        timestamp: now,
    });

    Ok(())
}
