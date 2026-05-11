use anchor_lang::prelude::*;

#[account]
pub struct CycleAccount {
    pub pool: Pubkey,
    pub cycle_index: u8,
    pub winner: Pubkey,
    pub winner_index: u8,
    pub payout_amount: u64,
    pub contributions_received: u8,
    pub started_at: i64,
    pub finalized_at: i64,
    pub is_finalized: bool,
    pub randomness_seed: [u8; 32],
    pub bump: u8,
}

impl CycleAccount {
    pub const LEN: usize = 8 + 32 + 1 + 32 + 1 + 8 + 1 + 8 + 8 + 1 + 32 + 1;
}
