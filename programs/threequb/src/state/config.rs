use anchor_lang::prelude::*;

#[account]
pub struct ProtocolConfig {
    pub authority: Pubkey,
    pub treasury: Pubkey,
    pub fee_bps: u16,
    pub max_pool_size: u8,
    pub min_reputation_public: u16,
    pub collateral_ratio: u8,
    pub insurance_enabled: bool,
    pub bump: u8,
}

impl ProtocolConfig {
    pub const LEN: usize = 8 + 32 + 32 + 2 + 1 + 2 + 1 + 1 + 1;
}
