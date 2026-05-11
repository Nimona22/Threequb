use anchor_lang::prelude::*;
use crate::state::pool::{PoolAccount, PoolState};
use crate::events::PoolActivated;
use crate::errors::ThreequbError;

#[derive(Accounts)]
pub struct ActivatePool<'info> {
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

pub fn handler(ctx: Context<ActivatePool>) -> Result<()> {
    let pool = &mut ctx.accounts.pool;
    require!(pool.state == PoolState::Locked, ThreequbError::InvalidStateTransition);

    pool.state = PoolState::Active;
    pool.activated_at = Clock::get()?.unix_timestamp;

    emit!(PoolActivated {
        pool: pool.key(),
        activated_at: pool.activated_at,
        member_count: pool.current_members,
    });

    Ok(())
}
