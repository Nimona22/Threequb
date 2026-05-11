use anchor_lang::prelude::*;

/// Stores the VRF randomness seed fulfilled by Switchboard oracle.
/// Flow: request randomness → oracle fulfills → seed stored here → select_winner reads it.
#[account]
pub struct RandomnessAccount {
    pub pool: Pubkey,
    pub cycle: u8,
    pub seed: [u8; 32],
    pub is_fulfilled: bool,
    pub requested_at: i64,
    pub fulfilled_at: i64,
    pub bump: u8,
}

impl RandomnessAccount {
    pub const LEN: usize = 8 + 32 + 1 + 32 + 1 + 8 + 8 + 1;
}
