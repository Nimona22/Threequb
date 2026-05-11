use anchor_lang::prelude::*;

#[error_code]
pub enum ThreequbError {
    #[msg("Pool is not in OPEN state")]
    PoolNotOpen,
    #[msg("Pool is not in ACTIVE state")]
    PoolNotActive,
    #[msg("Pool is already full")]
    PoolFull,
    #[msg("Pool is not completed")]
    PoolNotCompleted,
    #[msg("Member already joined this pool")]
    AlreadyJoined,
    #[msg("Member already received payout")]
    AlreadyReceivedPayout,
    #[msg("Member already contributed this cycle")]
    AlreadyContributed,
    #[msg("Member is defaulted")]
    MemberDefaulted,
    #[msg("Member is not active")]
    MemberNotActive,
    #[msg("Invalid contribution amount")]
    InvalidContributionAmount,
    #[msg("Invalid collateral amount")]
    InvalidCollateralAmount,
    #[msg("Collateral must be >= contribution amount")]
    CollateralTooLow,
    #[msg("Max members cannot exceed 10")]
    MaxMembersExceeded,
    #[msg("Contribution amount must be greater than zero")]
    ZeroContributionAmount,
    #[msg("Unauthorized signer")]
    Unauthorized,
    #[msg("Invalid pool state transition")]
    InvalidStateTransition,
    #[msg("No eligible winners available")]
    NoEligibleWinners,
    #[msg("Cycle not finalized")]
    CycleNotFinalized,
    #[msg("Cycle already finalized")]
    CycleAlreadyFinalized,
    #[msg("Randomness not yet fulfilled")]
    RandomnessNotFulfilled,
    #[msg("Math overflow")]
    MathOverflow,
    #[msg("Invalid cycle index")]
    InvalidCycleIndex,
    #[msg("Cannot exit after payout received")]
    CannotExitAfterPayout,
    #[msg("Replacement must deposit full collateral")]
    ReplacementCollateralRequired,
    #[msg("Parameters locked once pool is active")]
    ParametersLocked,
    #[msg("Fee vault withdrawal unauthorized")]
    FeeWithdrawalUnauthorized,
}
