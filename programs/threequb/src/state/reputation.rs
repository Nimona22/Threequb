use anchor_lang::prelude::*;

#[account]
pub struct ReputationAccount {
    pub member: Pubkey,
    pub score: u16,
    pub pools_completed: u16,
    pub pools_defaulted: u16,
    pub total_contributed: u64,
    pub total_received: u64,
    pub on_time_payments: u32,
    pub missed_payments: u32,
    pub bump: u8,
}

impl ReputationAccount {
    pub const LEN: usize = 8 + 32 + 2 + 2 + 2 + 8 + 8 + 4 + 4 + 1;
}
