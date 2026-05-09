use anchor_lang::prelude::*;

use crate::constants::{MAX_DESCRIPTION_LEN, MAX_NAME_LEN, MAX_URI_LEN};

#[account]
#[derive(InitSpace)]
pub struct Sku {
    /// Global SKU id.
    pub sku_id: u64,

    /// Claimd admin that created SKU.
    pub authority: Pubkey,

    #[max_len(MAX_NAME_LEN)]
    pub title: String,

    #[max_len(MAX_DESCRIPTION_LEN)]
    pub description: String,

    #[max_len(MAX_URI_LEN)]
    pub image_uri: String,

    /// Whether SKU can still be used.
    pub active: bool,

    pub created_at: i64,

    pub bump: u8,
}
