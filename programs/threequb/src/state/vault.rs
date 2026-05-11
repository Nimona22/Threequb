use anchor_lang::prelude::*;

#[account]
pub struct VaultAccount {
    pub pool: Pubkey,
    pub contribution_vault: Pubkey,
    pub collateral_vault: Pubkey,
    pub fee_vault: Pubkey,
    pub total_contributions: u64,
    pub total_collateral: u64,
    pub total_fees: u64,
    pub bump: u8,
}

impl VaultAccount {
    pub const LEN: usize = 8 + 32 + 32 + 32 + 32 + 8 + 8 + 8 + 1;
}
