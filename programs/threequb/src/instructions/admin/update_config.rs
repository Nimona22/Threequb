use anchor_lang::prelude::*;
use crate::state::config::ProtocolConfig;
use crate::errors::ThreequbError;

#[derive(Accounts)]
pub struct UpdateConfig<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,

    #[account(
        mut,
        has_one = authority,
        seeds = [b"config"],
        bump = config.bump
    )]
    pub config: Account<'info, ProtocolConfig>,
}

pub fn handler(
    ctx: Context<UpdateConfig>,
    fee_bps: u16,
    max_pool_size: u8,
    min_reputation_public: u16,
    collateral_ratio: u8,
    insurance_enabled: bool,
) -> Result<()> {
    require!(max_pool_size <= 10, ThreequbError::MaxMembersExceeded);
    require!(fee_bps <= 1000, ThreequbError::Unauthorized); // max 10% fee

    let config = &mut ctx.accounts.config;
    config.fee_bps = fee_bps;
    config.max_pool_size = max_pool_size;
    config.min_reputation_public = min_reputation_public;
    config.collateral_ratio = collateral_ratio;
    config.insurance_enabled = insurance_enabled;

    Ok(())
}
