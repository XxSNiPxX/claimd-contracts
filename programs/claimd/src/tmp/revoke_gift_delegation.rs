use anchor_lang::prelude::*;
use anchor_spl::token_2022::Token2022;
use anchor_spl::token_interface::{thaw_account, Mint, ThawAccount, TokenAccount};

use crate::constants::{GIFT_SEED, REDEMPTION_SEED};
use crate::errors::ClaimdError;
use crate::events::GiftDelegationRevoked;
use crate::state::{GiftDelegation, Redemption};

/// Original delegator revokes a gift delegation.
///
/// The mint's freeze authority is the Redemption PDA, so the thaw
/// CPI is signed with redemption seeds.
#[derive(Accounts)]
pub struct RevokeGiftDelegation<'info> {
    #[account(mut)]
    pub delegator: Signer<'info>,

    pub mint: InterfaceAccount<'info, Mint>,

    #[account(
        mut,
        token::mint = mint,
        token::authority = delegator,
    )]
    pub owner_token_account: InterfaceAccount<'info, TokenAccount>,

    #[account(
        mut,
        seeds = [REDEMPTION_SEED, mint.key().as_ref()],
        bump = redemption.bump,
        constraint = !redemption.redeemed
            @ ClaimdError::AlreadyRedeemed,
    )]
    pub redemption: Account<'info, Redemption>,

    #[account(
        mut,
        seeds = [GIFT_SEED, mint.key().as_ref()],
        bump = gift.bump,
        constraint = gift.delegator == delegator.key()
            @ ClaimdError::NotGiftDelegator,
        constraint = gift.active
            @ ClaimdError::NoActiveDelegation,
    )]
    pub gift: Account<'info, GiftDelegation>,

    pub token_program: Program<'info, Token2022>,
}

pub fn handler(ctx: Context<RevokeGiftDelegation>) -> Result<()> {
    let now = Clock::get()?.unix_timestamp;
    let mint_key = ctx.accounts.mint.key();
    let redemption_bump = ctx.accounts.redemption.bump;
    let recipient = ctx.accounts.gift.recipient;

    {
        let gift = &mut ctx.accounts.gift;
        gift.active = false;
        gift.revoked = true;
    }

    let redemption_seeds: &[&[u8]] = &[REDEMPTION_SEED, mint_key.as_ref(), &[redemption_bump]];
    let signer_seeds = &[redemption_seeds];

    thaw_account(CpiContext::new_with_signer(
        ctx.accounts.token_program.key(),
        ThawAccount {
            account: ctx.accounts.owner_token_account.to_account_info(),
            mint: ctx.accounts.mint.to_account_info(),
            authority: ctx.accounts.redemption.to_account_info(),
        },
        signer_seeds,
    ))?;

    {
        let redemption = &mut ctx.accounts.redemption;
        redemption.redemption_delegate = None;
        redemption.frozen = false;
    }

    emit!(GiftDelegationRevoked {
        mint: mint_key,
        delegator: ctx.accounts.delegator.key(),
        recipient,
        timestamp: now,
    });

    Ok(())
}
