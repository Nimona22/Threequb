use anchor_lang::prelude::*;

#[derive(AnchorSerialize, AnchorDeserialize, Clone, PartialEq, Eq)]
pub enum MemberStatus {
    Active,
    Defaulted,
    Replaced,
    Exited,
}

#[account]
pub struct MemberAccount {
    pub pool: Pubkey,
    pub member: Pubkey,
    pub member_index: u8,
    pub status: MemberStatus,
    pub has_received_payout: bool,
    pub collateral_locked: u64,
    pub total_contributed: u64,
    pub missed_cycles: u8,
    pub last_contribution_cycle: u8,
    pub joined_at: i64,
    pub bump: u8,
}

impl MemberAccount {
    pub const LEN: usize = 8 + 32 + 32 + 1 + 1 + 1 + 8 + 8 + 1 + 1 + 8 + 1;
}
