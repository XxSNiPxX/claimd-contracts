use anchor_lang::prelude::*;

/// Per-NFT lifecycle record. There is exactly one Redemption PDA
/// for every NFT minted by the program. It tracks:
///
///   - who originally bought it (immutable — refund right anchor)
///   - whether it's been redeemed
///   - whether it's currently frozen for transfer
///   - any active gift delegate
///   - escrow / fulfillment lifecycle flags
///
/// PDA seeds: `["redemption", mint]`
///
/// Storing this *as a PDA derived from the mint* means the program
/// can find the redemption record purely from the NFT — no extra
/// indirection. It also means the freeze authority on the NFT mint
/// is the Redemption PDA itself: the program can freeze/thaw on
/// behalf of the user without anyone holding a private key.
#[account]
#[derive(InitSpace)]
pub struct Redemption {
    pub mint: Pubkey,

    pub drop_id: u64,

    /// The original buyer. Refund destination is locked to this
    /// pubkey for the lifetime of the NFT — even if it's transferred,
    /// even if it's gifted, the original purchaser keeps the refund
    /// right.
    pub original_purchaser: Pubkey,

    /// Last-known owner. Updated lazily (we don't track every
    /// transfer, since transfers are blocked once frozen anyway).
    /// In practice, this stays equal to `original_purchaser` since
    /// transfers are blocked while a delegation is active or after
    /// redemption.
    pub current_owner: Pubkey,

    pub redeemed: bool,

    /// Whether the underlying token account is currently frozen
    /// (either because of an active gift delegation or because the
    /// NFT has been redeemed).
    pub frozen: bool,

    pub escrow_released: bool,

    /// If a gift delegation is active and has been claimed, this is
    /// the wallet that may redeem.
    pub redemption_delegate: Option<Pubkey>,

    /// Set when redemption succeeds.
    pub redeemed_by: Option<Pubkey>,

    pub created_at: i64,
    pub redeemed_at: Option<i64>,

    pub delivery_confirmed: bool,
    pub refunded: bool,

    /// Was this purchased with SOL (true) or USDC (false)? This
    /// determines the path taken by `release_escrow` / `refund_escrow`.
    pub payment_is_sol: bool,

    /// Amount escrowed at purchase time. Stored here for convenience
    /// even though it's also recoverable from the EscrowVault PDA.
    pub payment_amount: u64,

    pub bump: u8,
}

impl Redemption {
    /// Returns the wallet currently authorized to call `redeem_nft`.
    ///
    /// - If a delegation has been claimed, the delegate is the redeemer.
    /// - Otherwise, the current_owner is.
    pub fn active_redeemer(&self) -> Pubkey {
        match self.redemption_delegate {
            Some(d) => d,
            None => self.current_owner,
        }
    }
}
