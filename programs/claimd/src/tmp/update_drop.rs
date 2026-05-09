use anchor_lang::prelude::*;

use crate::constants::{CONFIG_SEED, DROP_SEED, MAX_URI_LEN};
use crate::errors::ClaimdError;
use crate::events::DropUpdated;
use crate::state::{Drop, PlatformConfig};

#[derive(Accounts)]
pub struct UpdateDrop<'info> {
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

pub fn handler(
    ctx: Context<UpdateDrop>,
    new_price_usdc: Option<u64>,
    new_price_sol: Option<u64>,
    new_metadata_uri: Option<String>,
    new_max_supply: Option<u64>,
) -> Result<()> {
    let drop = &mut ctx.accounts.drop;

    if let Some(p) = new_price_usdc {
        drop.price_usdc = p;
    }
    if let Some(p) = new_price_sol {
        drop.price_sol = p;
    }
    if let Some(uri) = new_metadata_uri {
        require!(uri.len() <= MAX_URI_LEN, ClaimdError::UriTooLong);
        drop.metadata_uri = uri;
    }
    if let Some(supply) = new_max_supply {
        // Can't shrink below already-minted count, otherwise a buyer
        // who paid expecting their slot to be valid could lose it.
        require!(supply >= drop.minted, ClaimdError::InvalidMaxSupply);
        drop.max_supply = supply;
    }

    emit!(DropUpdated {
        drop_id: drop.drop_id,
        price_usdc: drop.price_usdc,
        price_sol: drop.price_sol,
        max_supply: drop.max_supply,
        timestamp: Clock::get()?.unix_timestamp,
    });

    Ok(())
}
