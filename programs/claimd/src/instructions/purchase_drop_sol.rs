use anchor_lang::prelude::*;
use anchor_lang::system_program;
use anchor_spl::associated_token::AssociatedToken;
use anchor_spl::token_2022::spl_token_2022::instruction::AuthorityType;
use anchor_spl::token_2022::Token2022;
use anchor_spl::token_interface::{
    mint_to, set_authority, Mint, MintTo, SetAuthority, TokenAccount,
};

use crate::constants::{CONFIG_SEED, DROP_SEED, REDEMPTION_SEED, VAULT_SEED};
use crate::errors::ClaimdError;
use crate::events::PurchaseCompleted;
use crate::state::{Drop, EscrowVault, PlatformConfig, Redemption};

/// Purchase one NFT from a drop using native SOL.
///
/// Authority layout for the minted NFT:
///   - mint::authority         = drop PDA (revoked after first mint)
///   - mint::freeze_authority  = redemption PDA (per-NFT freeze tracking)
///
/// Signing therefore looks like:
///   - mint_to / set_authority → signed by `drop` seeds
///   - freeze_account / thaw_account (in other instructions)
///                              → signed by `redemption` seeds
///
/// Heavier accounts are boxed so deserialized payloads sit on the
/// heap rather than inflating the program's 4 KiB stack frame.
#[derive(Accounts)]
pub struct PurchaseDropSol<'info> {
    #[account(mut)]
    pub buyer: Signer<'info>,

    #[account(
        seeds = [CONFIG_SEED],
        bump = config.bump,
    )]
    pub config: Box<Account<'info, PlatformConfig>>,

    #[account(
        mut,
        seeds = [DROP_SEED, &drop.drop_id.to_le_bytes()],
        bump = drop.bump,
    )]
    pub drop: Box<Account<'info, Drop>>,

    #[account(
        init,
        payer = buyer,
        mint::decimals = 0,
        mint::authority = drop,
        mint::freeze_authority = redemption,
        mint::token_program = token_program,
    )]
    pub mint: Box<InterfaceAccount<'info, Mint>>,

    #[account(
        init,
        payer = buyer,
        associated_token::mint = mint,
        associated_token::authority = buyer,
        associated_token::token_program = token_program,
    )]
    pub buyer_token_account: Box<InterfaceAccount<'info, TokenAccount>>,

    #[account(
        init,
        payer = buyer,
        space = 8 + Redemption::INIT_SPACE,
        seeds = [REDEMPTION_SEED, mint.key().as_ref()],
        bump
    )]
    pub redemption: Box<Account<'info, Redemption>>,

    #[account(
        init,
        payer = buyer,
        space = 8 + EscrowVault::INIT_SPACE,
        seeds = [VAULT_SEED, mint.key().as_ref()],
        bump
    )]
    pub vault: Box<Account<'info, EscrowVault>>,

    pub token_program: Program<'info, Token2022>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub system_program: Program<'info, System>,
    pub rent: Sysvar<'info, Rent>,
}

pub fn handler(ctx: Context<PurchaseDropSol>) -> Result<()> {
    let drop_id = ctx.accounts.drop.drop_id;
    let drop_bump = ctx.accounts.drop.bump;
    let price = ctx.accounts.drop.price_sol;
    let minted = ctx.accounts.drop.minted;
    let max_supply = ctx.accounts.drop.max_supply;

    require!(
        ctx.accounts.drop.is_purchasable(),
        ClaimdError::DropInactive
    );
    require!(minted < max_supply, ClaimdError::DropSoldOut);
    require!(
        ctx.accounts.buyer.lamports() >= price,
        ClaimdError::InsufficientFunds
    );

    // -------------------------------------------------
    // Drop PDA signer (mint authority)
    // -------------------------------------------------
    let drop_id_bytes = drop_id.to_le_bytes();
    let drop_seeds: &[&[u8]] = &[DROP_SEED, &drop_id_bytes, &[drop_bump]];
    let signer_seeds = &[drop_seeds];

    // -------------------------------------------------
    // Move SOL into escrow vault PDA
    // -------------------------------------------------
    system_program::transfer(
        CpiContext::new(
            ctx.accounts.system_program.key(),
            system_program::Transfer {
                from: ctx.accounts.buyer.to_account_info(),
                to: ctx.accounts.vault.to_account_info(),
            },
        ),
        price,
    )?;

    // -------------------------------------------------
    // Mint NFT (drop signs as mint authority)
    // -------------------------------------------------
    mint_to(
        CpiContext::new_with_signer(
            ctx.accounts.token_program.key(),
            MintTo {
                mint: ctx.accounts.mint.to_account_info(),
                to: ctx.accounts.buyer_token_account.to_account_info(),
                authority: ctx.accounts.drop.to_account_info(),
            },
            signer_seeds,
        ),
        1,
    )?;

    // -------------------------------------------------
    // Permanently revoke mint authority
    // -------------------------------------------------
    set_authority(
        CpiContext::new_with_signer(
            ctx.accounts.token_program.key(),
            SetAuthority {
                account_or_mint: ctx.accounts.mint.to_account_info(),
                current_authority: ctx.accounts.drop.to_account_info(),
            },
            signer_seeds,
        ),
        AuthorityType::MintTokens,
        None,
    )?;

    let now = Clock::get()?.unix_timestamp;
    let mint_key = ctx.accounts.mint.key();
    let buyer_key = ctx.accounts.buyer.key();

    // -------------------------------------------------
    // Redemption state
    // -------------------------------------------------
    {
        let redemption = &mut ctx.accounts.redemption;
        redemption.mint = mint_key;
        redemption.drop_id = drop_id;
        redemption.original_purchaser = buyer_key;
        redemption.current_owner = buyer_key;
        redemption.redeemed = false;
        redemption.frozen = false;
        redemption.escrow_released = false;
        redemption.redemption_delegate = None;
        redemption.redeemed_by = None;
        redemption.created_at = now;
        redemption.redeemed_at = None;
        redemption.delivery_confirmed = false;
        redemption.refunded = false;
        redemption.payment_is_sol = true;
        redemption.payment_amount = price;
        redemption.bump = ctx.bumps.redemption;
    }

    // -------------------------------------------------
    // Vault state
    // -------------------------------------------------
    {
        let vault = &mut ctx.accounts.vault;
        vault.mint = mint_key;
        vault.amount = price;
        vault.is_sol = true;
        vault.bump = ctx.bumps.vault;
    }

    // -------------------------------------------------
    // Increment supply
    // -------------------------------------------------
    {
        let drop = &mut ctx.accounts.drop;
        drop.minted = drop
            .minted
            .checked_add(1)
            .ok_or(ClaimdError::MathOverflow)?;
    }

    emit!(PurchaseCompleted {
        drop_id,
        mint: mint_key,
        purchaser: buyer_key,
        amount: price,
        is_sol: true,
        timestamp: now,
    });

    Ok(())
}
