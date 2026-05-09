use anchor_lang::prelude::*;

use crate::constants::CONFIG_SEED;
use crate::events::PlatformInitialized;
use crate::state::PlatformConfig;

#[derive(Accounts)]
pub struct InitializePlatform<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,

    /// CHECK:
    /// Treasury destination controlled offchain by Claimd.
    pub treasury: UncheckedAccount<'info>,

    #[account(
        init,
        payer = authority,
        space = 8 + PlatformConfig::INIT_SPACE,
        seeds = [CONFIG_SEED],
        bump
    )]
    pub config: Account<'info, PlatformConfig>,

    pub system_program: Program<'info, System>,
}

pub fn handler(ctx: Context<InitializePlatform>) -> Result<()> {
    let config = &mut ctx.accounts.config;

    config.authority = ctx.accounts.authority.key();
    config.treasury = ctx.accounts.treasury.key();

    config.campaign_count = 0;
    config.sku_count = 0;

    config.paused = false;

    config.bump = ctx.bumps.config;

    emit!(PlatformInitialized {
        authority: config.authority,
        treasury: config.treasury,
        timestamp: Clock::get()?.unix_timestamp,
    });

    Ok(())
}
