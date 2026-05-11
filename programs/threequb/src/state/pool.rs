use anchor_lang::prelude::*;

#[derive(AnchorSerialize, AnchorDeserialize, Clone, PartialEq, Eq)]
pub enum PoolState {
    Open,
    Locked,
    Active,
    Completed,
}

#[account]
pub struct PoolAccount {
    pub authority: Pubkey,
    pub pool_id: u64,
    pub contribution_amount: u64,
    pub collateral_amount: u64,
    pub max_members: u8,
    pub current_members: u8,
    pub cycle_duration: i64,
    pub state: PoolState,
    pub current_cycle: u8,
    pub winner_index: u8,
    pub total_contributed: u64,
    pub created_at: i64,
    pub activated_at: i64,
    pub usdc_mint: Pubkey,
    pub vault: Pubkey,
    pub bump: u8,
}

impl PoolAccount {
    pub const LEN: usize = 8 + 32 + 8 + 8 + 8 + 1 + 1 + 8 + 1 + 1 + 1 + 8 + 8 + 8 + 32 + 32 + 1;
}
