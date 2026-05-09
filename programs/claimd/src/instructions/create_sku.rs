use anchor_lang::prelude::*;

use crate::constants::{CONFIG_SEED, MAX_DESCRIPTION_LEN, MAX_NAME_LEN, MAX_URI_LEN, SKU_SEED};

use crate::errors::ClaimdError;
use crate::events::SkuCreated;
use crate::state::{PlatformConfig, Sku};

#[derive(Accounts)]
pub struct CreateSku<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,

    #[account(
        mut,
        seeds = [CONFIG_SEED],
        bump = config.bump,
        has_one = authority @ ClaimdError::NotPlatformAuthority,
    )]
    pub config: Account<'info, PlatformConfig>,

    #[account(
        init,
        payer = authority,
        space = 8 + Sku::INIT_SPACE,
        seeds = [
            SKU_SEED,
            &(config.sku_count + 1).to_le_bytes()
        ],
        bump
    )]
    pub sku: Account<'info, Sku>,

    pub system_program: Program<'info, System>,
}

pub fn handler(
    ctx: Context<CreateSku>,
    title: String,
    description: String,
    image_uri: String,
) -> Result<()> {
    require!(title.len() <= MAX_NAME_LEN, ClaimdError::NameTooLong);

    require!(
        description.len() <= MAX_DESCRIPTION_LEN,
        ClaimdError::DescriptionTooLong
    );

    require!(image_uri.len() <= MAX_URI_LEN, ClaimdError::UriTooLong);

    let config = &mut ctx.accounts.config;

    config.sku_count = config
        .sku_count
        .checked_add(1)
        .ok_or(ClaimdError::MathOverflow)?;

    let sku_id = config.sku_count;

    let now = Clock::get()?.unix_timestamp;

    let sku = &mut ctx.accounts.sku;

    sku.sku_id = sku_id;
    sku.authority = ctx.accounts.authority.key();

    sku.title = title.clone();
    sku.description = description;
    sku.image_uri = image_uri;

    sku.active = true;

    sku.created_at = now;

    sku.bump = ctx.bumps.sku;

    emit!(SkuCreated {
        sku_id,
        title,
        timestamp: now,
    });

    Ok(())
}
