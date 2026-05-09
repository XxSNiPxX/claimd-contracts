use anchor_lang::prelude::*;

use crate::constants::{CONFIG_SEED, REDEMPTION_SEED};
use crate::errors::ClaimdError;
use crate::events::DeliveryConfirmed;
use crate::state::{PlatformConfig, Redemption};

/// Admin marks a redeemed NFT as having had its physical item
/// successfully delivered. This is a prerequisite to
/// `release_escrow`.
///
/// We do NOT require the NFT to have been redeemed first — in some
/// flows the admin may know the package shipped/arrived before the
/// recipient has formally redeemed on-chain. The escrow can't be
/// released until both `redeemed` and `delivery_confirmed`, though
/// (see release_escrow).
#[derive(Accounts)]
pub struct ConfirmDelivery<'info> {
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
        constraint = !redemption.delivery_confirmed @ ClaimdError::DeliveryAlreadyConfirmed,
        constraint = !redemption.refunded @ ClaimdError::AlreadyRefunded,
    )]
    pub redemption: Account<'info, Redemption>,
}

pub fn handler(ctx: Context<ConfirmDelivery>) -> Result<()> {
    let redemption = &mut ctx.accounts.redemption;
    redemption.delivery_confirmed = true;

    emit!(DeliveryConfirmed {
        mint: redemption.mint,
        timestamp: Clock::get()?.unix_timestamp,
    });

    Ok(())
}
