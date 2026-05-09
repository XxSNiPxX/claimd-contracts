use anchor_lang::prelude::*;

/// Singleton platform configuration.
///
/// PDA seeds: `["config"]`
///
/// Why a PDA (vs. just a config keypair):
///   - The address is deterministically derivable by clients without
///     needing to be told the config's pubkey out-of-band.
///   - Only the program can mutate it, since the program signs with
///     the seeds.
///
/// Anchor's `InitSpace` derives `INIT_SPACE` (the byte size of the
/// fields). The `8` we add later in `space = 8 + ...` is for Anchor's
/// account discriminator.
#[account]
#[derive(InitSpace)]
pub struct PlatformConfig {
    /// Admin authority — the only key allowed to create/update drops,
    /// confirm deliveries, and release/refund escrow.
    pub authority: Pubkey,

    /// Where successfully delivered escrow funds get routed.
    pub treasury: Pubkey,

    /// USDC mint accepted for purchases. Stored here (rather than
    /// being a hard-coded constant) so the same program can be
    /// deployed against mainnet USDC, devnet USDC, or a mock mint
    /// in tests.
    pub usdc_mint: Pubkey,

    pub bump: u8,
}
