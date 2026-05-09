use anchor_lang::prelude::*;

/// A pending or active gift delegation. Only one delegation per NFT
/// can be active at a time (enforced by the PDA seed and by checking
/// `active` on the existing account).
///
/// PDA seeds: `["gift", mint]`
///
/// Lifecycle:
///   create_gift_delegation -> active=true,  claimed=false, revoked=false
///   claim_gift             -> active=true,  claimed=true,  revoked=false
///   revoke_gift_delegation -> active=false, claimed=*,     revoked=true
///   redeem_nft (by delegate) -> the delegation is consumed but the
///     PDA is left around as a historical record.
///
/// We do NOT close this account on revoke/redeem so that re-creating
/// a delegation reuses the same PDA address (the seeds are still
/// valid) and so off-chain history is preserved. The
/// `create_gift_delegation` instruction uses `init_if_needed` to
/// handle the re-use case.
#[account]
#[derive(InitSpace)]
pub struct GiftDelegation {
    pub mint: Pubkey,

    /// The wallet that issued the gift. Must own the NFT at issuance
    /// time; only this wallet can revoke.
    pub delegator: Pubkey,

    pub recipient: Pubkey,

    /// Currently in force. Set false on revoke, on redemption, or if
    /// a fresh delegation is created (overwriting).
    pub active: bool,

    /// Whether the recipient has called claim_gift. Claiming flips
    /// the recipient into being the active redeemer in the
    /// associated Redemption PDA.
    pub claimed: bool,

    pub created_at: i64,

    /// Optional unix-timestamp expiry. If set and now > expires_at,
    /// claim_gift / redeem_nft via this delegation will fail.
    pub expires_at: Option<i64>,

    pub revoked: bool,

    pub bump: u8,
}

impl GiftDelegation {
    pub fn is_expired(&self, now: i64) -> bool {
        match self.expires_at {
            Some(exp) => now >= exp,
            None => false,
        }
    }
}
