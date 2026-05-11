use anchor_lang::prelude::*;

#[event]
pub struct PoolCreated {
    pub pool: Pubkey,
    pub authority: Pubkey,
    pub max_members: u8,
    pub contribution_amount: u64,
    pub collateral_amount: u64,
}

#[event]
pub struct MemberJoined {
    pub pool: Pubkey,
    pub member: Pubkey,
    pub member_index: u8,
    pub collateral_locked: u64,
}

#[event]
pub struct PoolActivated {
    pub pool: Pubkey,
    pub activated_at: i64,
    pub member_count: u8,
}

#[event]
pub struct ContributionMade {
    pub pool: Pubkey,
    pub member: Pubkey,
    pub cycle: u8,
    pub amount: u64,
    pub fee: u64,
}

#[event]
pub struct WinnerSelected {
    pub pool: Pubkey,
    pub cycle: u8,
    pub winner: Pubkey,
    pub winner_index: u8,
    pub payout_amount: u64,
}

#[event]
pub struct PayoutClaimed {
    pub pool: Pubkey,
    pub member: Pubkey,
    pub cycle: u8,
    pub amount: u64,
}

#[event]
pub struct CycleFinalized {
    pub pool: Pubkey,
    pub cycle: u8,
    pub finalized_at: i64,
}

#[event]
pub struct MemberDefaulted {
    pub pool: Pubkey,
    pub member: Pubkey,
    pub cycle: u8,
    pub collateral_slashed: u64,
}

#[event]
pub struct CollateralReleased {
    pub pool: Pubkey,
    pub member: Pubkey,
    pub amount: u64,
}

#[event]
pub struct MemberReplaced {
    pub pool: Pubkey,
    pub old_member: Pubkey,
    pub new_member: Pubkey,
    pub collateral_deposited: u64,
}

#[event]
pub struct FeesWithdrawn {
    pub treasury: Pubkey,
    pub amount: u64,
    pub withdrawn_at: i64,
}
