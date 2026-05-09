use anchor_lang::prelude::*;
use anchor_spl::token_2022::Token2022;
use anchor_spl::token_interface::{freeze_account, FreezeAccount, Mint, TokenAccount};

use crate::constants::{GIFT_SEED, REDEMPTION_SEED};
use crate::errors::ClaimdError;
use crate::events::NftRedeemed;
use crate::state::{GiftDelegation, Redemption};

#[derive(Accounts)]
pub struct RedeemNft<'info> {
    #[account(mut)]
    pub redeemer: Signer<'info>,

    pub mint: InterfaceAccount<'info, Mint>,

    #[account(
        mut,
        token::mint = mint,
        constraint = nft_token_account.owner == redemption.current_owner
            @ ClaimdError::OwnerMismatch,
        constraint = nft_token_account.amount == 1
            @ ClaimdError::TokenAccountEmpty,
    )]
    pub nft_token_account: InterfaceAccount<'info, TokenAccount>,

    #[account(
        mut,
        seeds = [REDEMPTION_SEED, mint.key().as_ref()],
        bump = redemption.bump,
        constraint = !redemption.redeemed @ ClaimdError::AlreadyRedeemed,
    )]
    pub redemption: Account<'info, Redemption>,

    #[account(
        mut,
        seeds = [GIFT_SEED, mint.key().as_ref()],
        bump,
    )]
    pub gift: Option<Account<'info, GiftDelegation>>,

    pub token_program: Program<'info, Token2022>,
}

pub fn handler(ctx: Context<RedeemNft>) -> Result<()> {
    let now = Clock::get()?.unix_timestamp;
    let signer_key = ctx.accounts.redeemer.key();

    let redemption_delegate = ctx.accounts.redemption.redemption_delegate;
    let current_owner = ctx.accounts.redemption.current_owner;
    let redemption_bump = ctx.accounts.redemption.bump;
    let mint_key = ctx.accounts.mint.key();
    let already_frozen = ctx.accounts.redemption.frozen;

    let redemption_ai = ctx.accounts.redemption.to_account_info();
    let nft_token_ai = ctx.accounts.nft_token_account.to_account_info();
    let mint_ai = ctx.accounts.mint.to_account_info();
    let token_program_id = ctx.accounts.token_program.key();
    let token_program_ai = ctx.accounts.token_program.to_account_info();

    let via_delegation = match redemption_delegate {
        Some(delegate) => {
            require_keys_eq!(signer_key, delegate, ClaimdError::InvalidRedeemer);

            let gift = ctx
                .accounts
                .gift
                .as_mut()
                .ok_or(ClaimdError::NoActiveDelegation)?;
            require!(gift.active, ClaimdError::NoActiveDelegation);
            require!(gift.claimed, ClaimdError::GiftAlreadyClaimed);
            require!(!gift.revoked, ClaimdError::GiftRevoked);
            require!(!gift.is_expired(now), ClaimdError::GiftExpired);
            gift.active = false;
            true
        }
        None => {
            require_keys_eq!(signer_key, current_owner, ClaimdError::InvalidRedeemer);
            false
        }
    };

    // Only freeze if the token account isn't already frozen
    // (e.g. a still-active delegation already froze it).
    if !already_frozen {
        let redemption_seeds: &[&[u8]] = &[REDEMPTION_SEED, mint_key.as_ref(), &[redemption_bump]];
        let signer_seeds = &[redemption_seeds];

        // CpiContext::new_with_signer in this Anchor version takes the
        // program's Pubkey, not its AccountInfo.
        let _ = token_program_ai; // silence unused warning if any
        freeze_account(CpiContext::new_with_signer(
            token_program_id,
            FreezeAccount {
                account: nft_token_ai,
                mint: mint_ai,
                authority: redemption_ai,
            },
            signer_seeds,
        ))?;
    }

    {
        let redemption = &mut ctx.accounts.redemption;
        redemption.redeemed = true;
        redemption.redeemed_by = Some(signer_key);
        redemption.redeemed_at = Some(now);
        redemption.frozen = true;
    }

    emit!(NftRedeemed {
        mint: mint_key,
        redeemed_by: signer_key,
        original_purchaser: ctx.accounts.redemption.original_purchaser,
        via_delegation,
        timestamp: now,
    });

    Ok(())
}
