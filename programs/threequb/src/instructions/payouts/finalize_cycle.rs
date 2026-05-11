use anchor_lang::prelude::*;
use crate::state::pool::{PoolAccount, PoolState};
use crate::state::cycle::CycleAccount;
use crate::events::CycleFinalized;
use crate::errors::ThreequbError;

#[derive(Accounts)]
pub struct FinalizeCycle<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,

    #[account(mut, has_one = authority)]
    pub pool: Account<'info, PoolAccount>,

    #[account(
        mut,
        seeds = [b"cycle", pool.key().as_ref(), pool.current_cycle.to_le_bytes().as_ref()],
        bump = cycle_account.bump
    )]
    pub cycle_account: Account<'info, CycleAccount>,
}

pub fn handler(ctx: Context<FinalizeCycle>) -> Result<()> {
    let pool = &mut ctx.accounts.pool;
    let cycle_account = &mut ctx.accounts.cycle_account;
    let clock = Clock::get()?;

    require!(!cycle_account.is_finalized, ThreequbError::CycleAlreadyFinalized);

    cycle_account.is_finalized = true;
    cycle_account.finalized_at = clock.unix_timestamp;

    let next_cycle = pool.current_cycle.checked_add(1).ok_or(ThreequbError::MathOverflow)?;

    if next_cycle >= pool.max_members {
        pool.state = PoolState::Completed;
    } else {
        pool.current_cycle = next_cycle;
    }

    emit!(CycleFinalized {
        pool: pool.key(),
        cycle: cycle_account.cycle_index,
        finalized_at: clock.unix_timestamp,
    });

    Ok(())
}
