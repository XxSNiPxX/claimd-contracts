use anchor_lang::prelude::*;
use anchor_spl::associated_token::AssociatedToken;
use anchor_spl::token::{
    transfer_checked,
    Mint as SplMint,
    Token as SplToken,
    TokenAccount as SplTokenAccount,
    TransferChecked,
};
use anchor_spl::token_2022::spl_token_2022::instruction::AuthorityType;
use anchor_spl::token_2022::Token2022;
use anchor_spl::token_interface::{
    mint_to, set_authority, Mint, MintTo, SetAuthority, TokenAccount,
};

use crate::constants::{CONFIG_SEED, DROP_SEED, REDEMPTION_SEED, VAULT_SEED};
use crate::errors::ClaimdError;
use crate::events::PurchaseCompleted;
use crate::state::{Drop, EscrowVault, PlatformConfig, Redemption};

/// Purchase one NFT from a drop using USDC.
///
/// Every non-program account is `Box<...>` so deserialized payloads
/// live on the heap. With this many `init` accounts the inline
/// layout otherwise overflows Solana's 4 KiB stack frame and aborts
/// with "Access violation in stack frame N".
#[derive(Accounts)]
pub struct PurchaseDropUsdc<'info> {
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
        address = config.usdc_mint @ ClaimdError::InvalidUsdcMint,
    )]
    pub usdc_mint: Box<Account<'info, SplMint>>,

    #[account(
        mut,
        token::mint = usdc_mint,
        token::authority = buyer,
    )]
    pub buyer_usdc_account: Box<Account<'info, SplTokenAccount>>,

    #[account(
        init,
        payer = buyer,
        mint::decimals = 0,
        mint::authority = drop,
        mint::freeze_authority = redemption,
        mint::token_program = nft_token_program,
    )]
    pub mint: Box<InterfaceAccount<'info, Mint>>,

    #[account(
        init,
        payer = buyer,
        associated_token::mint = mint,
        associated_token::authority = buyer,
        associated_token::token_program = nft_token_program,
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

    #[account(
        init_if_needed,
        payer = buyer,
        associated_token::mint = usdc_mint,
        associated_token::authority = vault,
        associated_token::token_program = usdc_token_program,
    )]
    pub vault_usdc_account: Box<Account<'info, SplTokenAccount>>,

    pub nft_token_program: Program<'info, Token2022>,
    pub usdc_token_program: Program<'info, SplToken>,

    pub associated_token_program: Program<'info, AssociatedToken>,
    pub system_program: Program<'info, System>,
    pub rent: Sysvar<'info, Rent>,
}

pub fn handler(ctx: Context<PurchaseDropUsdc>) -> Result<()> {
    let drop_id = ctx.accounts.drop.drop_id;
    let drop_bump = ctx.accounts.drop.bump;
    let minted = ctx.accounts.drop.minted;
    let max_supply = ctx.accounts.drop.max_supply;
    let price = ctx.accounts.drop.price_usdc;

    require!(ctx.accounts.drop.is_purchasable(), ClaimdError::DropInactive);
    require!(minted < max_supply, ClaimdError::DropSoldOut);
    require!(
        ctx.accounts.buyer_usdc_account.amount >= price,
        ClaimdError::InsufficientFunds
    );

    let drop_id_bytes = drop_id.to_le_bytes();
    let drop_seeds: &[&[u8]] = &[DROP_SEED, &drop_id_bytes, &[drop_bump]];
    let signer_seeds = &[drop_seeds];

    let drop_ai = ctx.accounts.drop.to_account_info();
    let mint_ai = ctx.accounts.mint.to_account_info();
    let buyer_token_ai = ctx.accounts.buyer_token_account.to_account_info();
    let usdc_decimals = ctx.accounts.usdc_mint.decimals;

    // Pubkey-form program args; runtime resolves AccountInfo from the
    // accounts list.
    transfer_checked(
        CpiContext::new(
            ctx.accounts.usdc_token_program.key(),
            TransferChecked {
                from: ctx.accounts.buyer_usdc_account.to_account_info(),
                mint: ctx.accounts.usdc_mint.to_account_info(),
                to: ctx.accounts.vault_usdc_account.to_account_info(),
                authority: ctx.accounts.buyer.to_account_info(),
            },
        ),
        price,
        usdc_decimals,
    )?;

    mint_to(
        CpiContext::new_with_signer(
            ctx.accounts.nft_token_program.key(),
            MintTo {
                mint: mint_ai.clone(),
                to: buyer_token_ai,
                authority: drop_ai.clone(),
            },
            signer_seeds,
        ),
        1,
    )?;

    set_authority(
        CpiContext::new_with_signer(
            ctx.accounts.nft_token_program.key(),
            SetAuthority {
                account_or_mint: mint_ai,
                current_authority: drop_ai,
            },
            signer_seeds,
        ),
        AuthorityType::MintTokens,
        None,
    )?;

    let now = Clock::get()?.unix_timestamp;
    let mint_key = ctx.accounts.mint.key();
    let buyer_key = ctx.accounts.buyer.key();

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
        redemption.payment_is_sol = false;
        redemption.payment_amount = price;
        redemption.bump = ctx.bumps.redemption;
    }

    {
        let vault = &mut ctx.accounts.vault;
        vault.mint = mint_key;
        vault.amount = price;
        vault.is_sol = false;
        vault.bump = ctx.bumps.vault;
    }

    {
        let drop = &mut ctx.accounts.drop;
        drop.minted = drop.minted.checked_add(1).ok_or(ClaimdError::MathOverflow)?;
    }

    emit!(PurchaseCompleted {
        drop_id,
        mint: mint_key,
        purchaser: buyer_key,
        amount: price,
        is_sol: false,
        timestamp: now,
    });

    Ok(())
}
