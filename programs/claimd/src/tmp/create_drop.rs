use anchor_lang::prelude::*;

use crate::constants::{CONFIG_SEED, DROP_SEED, MAX_NAME_LEN, MAX_URI_LEN};
use crate::errors::ClaimdError;
use crate::events::DropCreated;
use crate::state::{Drop, PlatformConfig};

#[derive(Accounts)]
#[instruction(drop_id: u64)]
pub struct CreateDrop<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,

    #[account(
        seeds = [CONFIG_SEED],
        bump = config.bump,
        has_one = authority @ ClaimdError::NotPlatformAuthority,
    )]
    pub config: Account<'info, PlatformConfig>,

    #[account(
        init,
        payer = authority,
        space = 8 + Drop::INIT_SPACE,
        seeds = [DROP_SEED, &drop_id.to_le_bytes()],
        bump
    )]
    pub drop: Account<'info, Drop>,

    pub system_program: Program<'info, System>,
}

pub fn handler(
    ctx: Context<CreateDrop>,
    drop_id: u64,
    name: String,
    metadata_uri: String,
    price_usdc: u64,
    price_sol: u64,
    max_supply: u64,
) -> Result<()> {
    require!(name.len() <= MAX_NAME_LEN, ClaimdError::NameTooLong);
    require!(metadata_uri.len() <= MAX_URI_LEN, ClaimdError::UriTooLong);

    let drop = &mut ctx.accounts.drop;
    drop.drop_id = drop_id;
    drop.authority = ctx.accounts.authority.key();
    drop.name = name.clone();
    drop.metadata_uri = metadata_uri;
    drop.price_usdc = price_usdc;
    drop.price_sol = price_sol;
    drop.max_supply = max_supply;
    drop.minted = 0;
    drop.active = true;
    drop.created_at = Clock::get()?.unix_timestamp;
    drop.bump = ctx.bumps.drop;

    emit!(DropCreated {
        drop_id,
        name,
        price_usdc,
        price_sol,
        max_supply,
        timestamp: drop.created_at,
    });

    Ok(())
}
