use anchor_lang::prelude::*;

use crate::constants::{CONFIG_SEED, MAX_DESCRIPTION_LEN, MAX_NAME_LEN, MAX_URI_LEN, SKU_SEED};

use crate::errors::ClaimdError;
use crate::events::SkuUpdated;

use crate::state::{PlatformConfig, Sku};

#[derive(Accounts)]
pub struct UpdateSku<'info> {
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
            SKU_SEED,
            &sku.sku_id.to_le_bytes()
        ],
        bump = sku.bump,
    )]
    pub sku: Account<'info, Sku>,
}

pub fn handler(
    ctx: Context<UpdateSku>,
    new_title: Option<String>,
    new_description: Option<String>,
    new_image_uri: Option<String>,
    new_active: Option<bool>,
) -> Result<()> {
    let sku = &mut ctx.accounts.sku;

    if let Some(title) = new_title {
        require!(title.len() <= MAX_NAME_LEN, ClaimdError::NameTooLong);

        sku.title = title;
    }

    if let Some(description) = new_description {
        require!(
            description.len() <= MAX_DESCRIPTION_LEN,
            ClaimdError::DescriptionTooLong
        );

        sku.description = description;
    }

    if let Some(image_uri) = new_image_uri {
        require!(image_uri.len() <= MAX_URI_LEN, ClaimdError::UriTooLong);

        sku.image_uri = image_uri;
    }

    if let Some(active) = new_active {
        sku.active = active;
    }

    emit!(SkuUpdated {
        sku_id: sku.sku_id,
        timestamp: Clock::get()?.unix_timestamp,
    });

    Ok(())
}
