use anchor_lang::prelude::*;

use crate::constants::CONFIG_SEED;
use crate::events::PlatformInitialized;
use crate::state::PlatformConfig;

/// One-time platform setup. Anyone can call this *the first time*
/// (since there's no prior config to authenticate against), so in
/// practice the deployer should call this immediately after `anchor
/// deploy` or risk being squatted.
#[derive(Accounts)]
pub struct InitializePlatform<'info> {
    /// The wallet calling this becomes the platform admin.
    #[account(mut)]
    pub authority: Signer<'info>,

    /// Treasury wallet that will receive released escrow funds.
    /// CHECK: Just a destination pubkey — no constraint needed
    /// beyond the storage we record.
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
    config.bump = ctx.bumps.config;

    emit!(PlatformInitialized {
        authority: config.authority,
        treasury: config.treasury,
        usdc_mint: Pubkey::default(),
        timestamp: Clock::get()?.unix_timestamp,
    });

    Ok(())
}
