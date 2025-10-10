use anchor_lang::prelude::*;

#[error_code]
pub enum BettingError {
    #[msg("Unauthorized action")]
    Unauthorized,
    #[msg("Market already settled")]
    AlreadySettled,
    #[msg("Bet amount too low")]
    InvalidBetAmount,
    #[msg("Market not yet settled")]
    NotSettled,
    #[msg("Fee basis points exceed permitted maximum")]
    FeeTooHigh,
    #[msg("Configuration already initialized")]
    ConfigAlreadyInitialized,
    #[msg("Question exceeds maximum length")]
    QuestionTooLong,
    #[msg("Too many options provided")]
    TooManyOptions,
    #[msg("At least two options are required")]
    NotEnoughOptions,
    #[msg("Option text exceeds maximum length")]
    OptionTooLong,
    #[msg("Provided deadline must be in the future")]
    InvalidDeadline,
    #[msg("Market is already closed")]
    AlreadyClosed,
    #[msg("Market is not yet closed")]
    MarketNotClosed,
    #[msg("Market deadline has passed")]
    DeadlinePassed,
    #[msg("Market deadline has not yet been reached")]
    DeadlineNotReached,
    #[msg("Option index out of range")]
    InvalidOptionIndex,
    #[msg("Bet has already been claimed")]
    BetAlreadyClaimed,
    #[msg("No winnings available for this bet")]
    NoWinnings,
    #[msg("Numerical overflow occurred")]
    NumericalOverflow,
    #[msg("Vault does not have enough tokens to fulfill this claim")]
    InsufficientVaultBalance,
}
