use crate::errors::ThreequbError;
use crate::state::pool::{PoolAccount, PoolState};
use anchor_lang::prelude::*;

pub fn assert_pool_open(pool: &PoolAccount) -> Result<()> {
    require!(pool.state == PoolState::Open, ThreequbError::PoolNotOpen);
    Ok(())
}

pub fn assert_pool_active(pool: &PoolAccount) -> Result<()> {
    require!(pool.state == PoolState::Active, ThreequbError::PoolNotActive);
    Ok(())
}

pub fn assert_max_members(max: u8) -> Result<()> {
    require!(max <= 10, ThreequbError::MaxMembersExceeded);
    require!(max > 0, ThreequbError::MaxMembersExceeded);
    Ok(())
}

pub fn assert_contribution_amount(amount: u64) -> Result<()> {
    require!(amount > 0, ThreequbError::ZeroContributionAmount);
    Ok(())
}

pub fn assert_collateral_amount(collateral: u64, contribution: u64) -> Result<()> {
    require!(collateral >= contribution, ThreequbError::CollateralTooLow);
    Ok(())
}
