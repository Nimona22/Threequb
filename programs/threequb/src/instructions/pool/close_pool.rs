use anchor_lang::prelude::*;
use crate::state::pool::{PoolAccount, PoolState};
use crate::errors::ThreequbError;

#[derive(Accounts)]
pub struct ClosePool<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,

    #[account(
        mut,
        has_one = authority,
        seeds = [b"pool", authority.key().as_ref(), pool.pool_id.to_le_bytes().as_ref()],
        bump = pool.bump
    )]
    pub pool: Account<'info, PoolAccount>,
}

pub fn handler(ctx: Context<ClosePool>) -> Result<()> {
    let pool = &mut ctx.accounts.pool;
    require!(
        pool.state == PoolState::Open || pool.state == PoolState::Completed,
        ThreequbError::InvalidStateTransition
    );
    pool.state = PoolState::Completed;
    Ok(())
}
