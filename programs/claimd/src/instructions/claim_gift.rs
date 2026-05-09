use anchor_lang::prelude::*;

use crate::constants::{GIFT_SEED, REDEMPTION_SEED};
use crate::errors::ClaimdError;
use crate::events::GiftClaimed;
use crate::state::{GiftDelegation, Redemption};

/// Recipient claims a delegated redemption right.
///
/// This is a separate step from `redeem_nft` so that the recipient
/// can confirm acceptance before the underlying NFT is irreversibly
/// redeemed. After claim_gift, the recipient is the active redeemer
/// and can call redeem_nft at their convenience.
///
/// Allowed iff:
///   - signer == gift.recipient
///   - gift.active == true
///   - gift.claimed == false
///   - gift.revoked == false
///   - gift not expired
///   - redemption not yet redeemed
#[derive(Accounts)]
pub struct ClaimGift<'info> {
    #[account(mut)]
    pub recipient: Signer<'info>,

    /// CHECK: This is just used to derive the PDA seeds for the gift /
    /// redemption accounts. Identity is verified via constraints on
    /// those accounts.
    pub mint: UncheckedAccount<'info>,

    #[account(
        mut,
        seeds = [GIFT_SEED, mint.key().as_ref()],
        bump = gift.bump,
        constraint = gift.recipient == recipient.key() @ ClaimdError::NotGiftRecipient,
        constraint = gift.active @ ClaimdError::NoActiveDelegation,
        constraint = !gift.claimed @ ClaimdError::GiftAlreadyClaimed,
        constraint = !gift.revoked @ ClaimdError::GiftRevoked,
    )]
    pub gift: Account<'info, GiftDelegation>,

    #[account(
        mut,
        seeds = [REDEMPTION_SEED, mint.key().as_ref()],
        bump = redemption.bump,
        constraint = !redemption.redeemed @ ClaimdError::AlreadyRedeemed,
    )]
    pub redemption: Account<'info, Redemption>,
}

pub fn handler(ctx: Context<ClaimGift>) -> Result<()> {
    let now = Clock::get()?.unix_timestamp;
    let gift = &mut ctx.accounts.gift;

    require!(!gift.is_expired(now), ClaimdError::GiftExpired);

    gift.claimed = true;

    // Recipient is now the active redeemer for the Redemption PDA.
    // We've already set redemption.redemption_delegate at delegation
    // creation time; this just confirms the recipient has accepted.
    let redemption = &mut ctx.accounts.redemption;
    redemption.redemption_delegate = Some(ctx.accounts.recipient.key());

    emit!(GiftClaimed {
        mint: ctx.accounts.mint.key(),
        delegator: gift.delegator,
        recipient: ctx.accounts.recipient.key(),
        timestamp: now,
    });

    Ok(())
}
