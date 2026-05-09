use anchor_lang::prelude::*;

#[error_code]
pub enum ClaimdError {
    // =====================================================
    // Authorization
    // =====================================================
    #[msg("Unauthorized")]
    Unauthorized,

    #[msg("Not platform authority")]
    NotPlatformAuthority,

    // =====================================================
    // Campaign
    // =====================================================
    #[msg("Campaign inactive")]
    CampaignInactive,

    #[msg("Campaign paused")]
    CampaignPaused,

    #[msg("Campaign already finalized")]
    CampaignAlreadyFinalized,

    #[msg("Campaign not finalized")]
    CampaignNotFinalized,

    #[msg("Campaign already completed")]
    CampaignCompleted,

    #[msg("Campaign cancelled")]
    CampaignCancelled,

    #[msg("Campaign already refunded")]
    CampaignAlreadyRefunded,

    #[msg("Campaign escrow already released")]
    EscrowAlreadyReleased,

    #[msg("Invalid campaign state")]
    InvalidCampaignState,

    #[msg("Campaign still active")]
    CampaignStillActive,

    // =====================================================
    // SKU
    // =====================================================
    #[msg("SKU inactive")]
    SkuInactive,

    #[msg("Invalid SKU quantity")]
    InvalidSkuQuantity,

    // =====================================================
    // Winner
    // =====================================================
    #[msg("Winner already claimed")]
    RewardAlreadyClaimed,

    #[msg("Invalid winner state transition")]
    InvalidWinnerState,

    #[msg("Winner already completed")]
    WinnerAlreadyCompleted,

    // =====================================================
    // Escrow
    // =====================================================
    #[msg("Escrow already refunded")]
    EscrowAlreadyRefunded,

    #[msg("Insufficient escrow balance")]
    InsufficientEscrowBalance,

    // =====================================================
    // Validation
    // =====================================================
    #[msg("Name too long")]
    NameTooLong,

    #[msg("Symbol too long")]
    SymbolTooLong,

    #[msg("URI too long")]
    UriTooLong,

    #[msg("Description too long")]
    DescriptionTooLong,

    #[msg("Math overflow")]
    MathOverflow,
}
