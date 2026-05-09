use anchor_lang::prelude::*;

/// Custom program errors.
///
/// Anchor assigns error codes starting at 6000.
///
/// Grouping errors by subsystem makes debugging easier:
/// - authorization
/// - drop lifecycle
/// - purchases
/// - NFT/redemption state
/// - gift delegation
/// - escrow
/// - account validation
#[error_code]
pub enum ClaimdError {
    // =========================================================
    // Authorization
    // =========================================================
    #[msg("Caller is not authorized for this action")]
    Unauthorized,

    #[msg("Signer does not match platform authority")]
    NotPlatformAuthority,

    #[msg("Signer is neither NFT owner nor delegated recipient")]
    InvalidRedeemer,

    // =========================================================
    // Drop lifecycle
    // =========================================================
    #[msg("Drop is paused or inactive")]
    DropInactive,

    #[msg("Drop maximum supply reached")]
    DropSoldOut,

    #[msg("Provided name exceeds maximum length")]
    NameTooLong,

    #[msg("Provided metadata URI exceeds maximum length")]
    UriTooLong,

    #[msg("max_supply cannot be reduced below minted count")]
    InvalidMaxSupply,

    // =========================================================
    // Purchase
    // =========================================================
    #[msg("Insufficient funds")]
    InsufficientFunds,

    #[msg("Arithmetic overflow")]
    MathOverflow,

    // =========================================================
    // Redemption / NFT state
    // =========================================================
    #[msg("NFT already redeemed")]
    AlreadyRedeemed,

    #[msg("NFT is frozen")]
    TransferFrozen,

    #[msg("Token account does not hold NFT")]
    TokenAccountEmpty,

    // =========================================================
    // Gift delegation
    // =========================================================
    #[msg("Gift delegation already exists")]
    DelegationExists,

    #[msg("No active gift delegation exists")]
    NoActiveDelegation,

    #[msg("Gift already claimed")]
    GiftAlreadyClaimed,

    #[msg("Gift delegation revoked")]
    GiftRevoked,

    #[msg("Gift delegation expired")]
    GiftExpired,

    #[msg("Caller is not designated recipient")]
    NotGiftRecipient,

    #[msg("Caller is not original delegator")]
    NotGiftDelegator,

    #[msg("NFT already delegated")]
    AlreadyDelegated,

    // =========================================================
    // Escrow
    // =========================================================
    #[msg("Escrow already released")]
    EscrowAlreadyReleased,

    #[msg("Refund already processed")]
    AlreadyRefunded,

    #[msg("Delivery not confirmed")]
    DeliveryNotConfirmed,

    #[msg("Delivery already confirmed")]
    DeliveryAlreadyConfirmed,

    #[msg("Escrow already refunded")]
    EscrowAlreadyRefunded,

    // =========================================================
    // Account validation
    // =========================================================
    #[msg("Account owner mismatch")]
    OwnerMismatch,

    #[msg("Mint mismatch between accounts")]
    MintMismatch,

    #[msg("Original purchaser mismatch")]
    OriginalPurchaserMismatch,
}
