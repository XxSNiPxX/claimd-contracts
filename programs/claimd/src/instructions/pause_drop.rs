use anchor_lang::prelude::*;

use crate::constants::{CONFIG_SEED, DROP_SEED};
use crate::errors::ClaimdError;
use crate::events::DropPaused;
use crate::state::{Drop, PlatformConfig};

#[derive(Accounts)]
pub struct PauseDrop<'info> {
    pub authority: Signer<'info>,

    #[account(
        seeds = [CONFIG_SEED],
        bump = config.bump,
        has_one = authority @ ClaimdError::NotPlatformAuthority,
    )]
    pub config: Account<'info, PlatformConfig>,

    #[account(
        mut,
        seeds = [DROP_SEED, &drop.drop_id.to_le_bytes()],
        bump = drop.bump,
    )]
    pub drop: Account<'info, Drop>,
}

pub fn handler(ctx: Context<PauseDrop>, paused: bool) -> Result<()> {
    let drop = &mut ctx.accounts.drop;
    // `active = !paused` — the public-facing flag is "active", we
    // accept "paused" from the caller because that's the more
    // intuitive verb at the call site.
    drop.active = !paused;

    emit!(DropPaused {
        drop_id: drop.drop_id,
        paused,
        timestamp: Clock::get()?.unix_timestamp,
    });

    Ok(())
}
