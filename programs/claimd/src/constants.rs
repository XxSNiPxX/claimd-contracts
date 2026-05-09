use anchor_lang::prelude::*;

// =========================================================
// PDA Seeds
// =========================================================

pub const CONFIG_SEED: &[u8] = b"config";

pub const SKU_SEED: &[u8] = b"sku";

pub const CAMPAIGN_SEED: &[u8] = b"campaign";

pub const CAMPAIGN_SKU_SEED: &[u8] = b"campaign_sku";

pub const WINNER_SEED: &[u8] = b"winner";

pub const VAULT_SEED: &[u8] = b"vault";

// =========================================================
// String Limits
// =========================================================

pub const MAX_NAME_LEN: usize = 64;

pub const MAX_SYMBOL_LEN: usize = 16;

pub const MAX_URI_LEN: usize = 256;

pub const MAX_DESCRIPTION_LEN: usize = 512;
