//! Shared constants. Centralizing the seed strings makes it harder to
//! mistype a seed and end up with a different (still-valid) PDA, which
//! would break account validation silently.

use anchor_lang::prelude::*;

#[constant]
pub const CONFIG_SEED: &[u8] = b"config";

#[constant]
pub const DROP_SEED: &[u8] = b"drop";

#[constant]
pub const REDEMPTION_SEED: &[u8] = b"redemption";

#[constant]
pub const VAULT_SEED: &[u8] = b"vault";

#[constant]
pub const GIFT_SEED: &[u8] = b"gift";

/// Maximum length for a Drop's display name (in bytes).
pub const MAX_NAME_LEN: usize = 64;

/// Maximum length for a metadata URI (in bytes). 200 fits typical
/// Arweave / IPFS gateway URLs comfortably.
pub const MAX_URI_LEN: usize = 200;
