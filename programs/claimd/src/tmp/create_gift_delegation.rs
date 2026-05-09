use anchor_lang::prelude::*;
use anchor_spl::token_2022::Token2022;
use anchor_spl::token_interface::{freeze_account, FreezeAccount, Mint, TokenAccount};

use crate::constants::{GIFT_SEED, REDEMPTION_SEED};
use crate::errors::ClaimdError;
use crate::events::GiftDelegationCreated;
use crate::state::{GiftDelegation, Redemption};

/// Owner delegates redemption rights to another wallet.
///
/// The mint's freeze authority is the Redemption PDA (set by
/// `purchase_drop_sol`), so this instruction signs the freeze CPI
/// with the redemption seeds — no `drop` account is required here.
#[derive(Accounts)]
pub struct CreateGiftDelegation<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,

    pub mint: InterfaceAccount<'info, Mint>,

    #[account(
        mut,
        token::mint = mint,
        token::authority = owner,
        constraint = owner_token_account.amount == 1
            @ ClaimdError::TokenAccountEmpty,
    )]
    pub owner_token_account: InterfaceAccount<'info, TokenAccount>,

    #[account(
        mut,
        seeds = [REDEMPTION_SEED, mint.key().as_ref()],
        bump = redemption.bump,
        constraint = redemption.mint == mint.key()
            @ ClaimdError::MintMismatch,
        constraint = redemption.current_owner == owner.key()
            @ ClaimdError::Unauthorized,
        constraint = !redemption.redeemed
            @ ClaimdError::AlreadyRedeemed,
    )]
    pub redemption: Account<'info, Redemption>,

    #[account(
        init_if_needed,
        payer = owner,
        space = 8 + GiftDelegation::INIT_SPACE,
        seeds = [GIFT_SEED, mint.key().as_ref()],
        bump
    )]
    pub gift: Account<'info, GiftDelegation>,

    pub token_program: Program<'info, Token2022>,
    pub system_program: Program<'info, System>,
}

pub fn handler(
    ctx: Context<CreateGiftDelegation>,
    recipient: Pubkey,
    expires_at: Option<i64>,
) -> Result<()> {
    let now = Clock::get()?.unix_timestamp;
    let mint_key = ctx.accounts.mint.key();
    let redemption_bump = ctx.accounts.redemption.bump;

    {
        let gift = &mut ctx.accounts.gift;
        require!(!gift.active, ClaimdError::DelegationExists);
        gift.mint = mint_key;
        gift.delegator = ctx.accounts.owner.key();
        gift.recipient = recipient;
        gift.active = true;
        gift.claimed = false;
        gift.created_at = now;
        gift.expires_at = expires_at;
        gift.revoked = false;
        gift.bump = ctx.bumps.gift;
    }

    // Sign as redemption PDA (the mint's freeze authority).
    let redemption_seeds: &[&[u8]] = &[REDEMPTION_SEED, mint_key.as_ref(), &[redemption_bump]];
    let signer_seeds = &[redemption_seeds];

    freeze_account(CpiContext::new_with_signer(
        ctx.accounts.token_program.key(),
        FreezeAccount {
            account: ctx.accounts.owner_token_account.to_account_info(),
            mint: ctx.accounts.mint.to_account_info(),
            authority: ctx.accounts.redemption.to_account_info(),
        },
        signer_seeds,
    ))?;

    {
        let redemption = &mut ctx.accounts.redemption;
        redemption.redemption_delegate = Some(recipient);
        redemption.frozen = true;
    }

    emit!(GiftDelegationCreated {
        mint: mint_key,
        delegator: ctx.accounts.owner.key(),
        recipient,
        expires_at,
        timestamp: now,
    });

    Ok(())
}
