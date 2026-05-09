// programs/claimd/src/instructions/add_campaign_sku.rs

use anchor_lang::prelude::*;

use crate::constants::{CAMPAIGN_SEED, CAMPAIGN_SKU_SEED, CONFIG_SEED, SKU_SEED};

use crate::errors::ClaimdError;

use crate::events::CampaignSkuAdded;

use crate::state::{Campaign, CampaignSku, PlatformConfig, Sku};

#[derive(Accounts)]
pub struct AddCampaignSku<'info> {
    #[account(mut)]
    pub creator: Signer<'info>,

    #[account(
        seeds = [CONFIG_SEED],
        bump = config.bump,
    )]
    pub config: Account<'info, PlatformConfig>,

    #[account(
        mut,
        seeds = [
            CAMPAIGN_SEED,
            &campaign.campaign_id.to_le_bytes(),
        ],
        bump = campaign.bump,
        constraint =
            campaign.creator == creator.key()
            @ ClaimdError::Unauthorized,
        constraint =
            !campaign.finalized
            @ ClaimdError::CampaignAlreadyFinalized,
    )]
    pub campaign: Account<'info, Campaign>,

    #[account(
        seeds = [
            SKU_SEED,
            &sku.sku_id.to_le_bytes(),
        ],
        bump = sku.bump,
        constraint =
            sku.active
            @ ClaimdError::SkuInactive,
    )]
    pub sku: Account<'info, Sku>,

    #[account(
        init,
        payer = creator,
        space = 8 + CampaignSku::INIT_SPACE,
        seeds = [
            CAMPAIGN_SKU_SEED,
            campaign.key().as_ref(),
            &campaign
                .campaign_sku_count
                .to_le_bytes(),
        ],
        bump
    )]
    pub campaign_sku: Account<'info, CampaignSku>,

    pub system_program: Program<'info, System>,
}

pub fn handler(ctx: Context<AddCampaignSku>, quantity: u32) -> Result<()> {
    require!(quantity > 0, ClaimdError::InvalidSkuQuantity,);

    let campaign = &mut ctx.accounts.campaign;

    let now = Clock::get()?.unix_timestamp;

    // =====================================================
    // Current ID BEFORE increment
    // =====================================================

    let campaign_sku_id: u64 = campaign.campaign_sku_count.into();

    // =====================================================
    // Increment counter AFTER PDA derivation
    // =====================================================

    campaign.campaign_sku_count = campaign
        .campaign_sku_count
        .checked_add(1)
        .ok_or(ClaimdError::MathOverflow)?;

    // =====================================================
    // Campaign SKU
    // =====================================================

    let campaign_sku = &mut ctx.accounts.campaign_sku;

    campaign_sku.campaign = campaign.key();

    campaign_sku.sku = ctx.accounts.sku.key();

    campaign_sku.campaign_sku_id = campaign_sku_id;

    campaign_sku.quantity = quantity;

    campaign_sku.allocated = 0;

    campaign_sku.created_at = now;

    campaign_sku.bump = ctx.bumps.campaign_sku;

    // =====================================================
    // Event
    // =====================================================

    emit!(CampaignSkuAdded {
        campaign_id: campaign.campaign_id,

        sku_id: ctx.accounts.sku.sku_id,

        quantity,

        timestamp: now,
    });

    Ok(())
}
