use anchor_lang::prelude::*;
use crate::state::pool::PoolAccount;
use crate::state::member::MemberAccount;
use crate::utils::validation::assert_pool_active;
use crate::errors::ThreequbError;

#[derive(Accounts)]
pub struct MarkMissed<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,

    #[account(mut, has_one = authority)]
    pub pool: Account<'info, PoolAccount>,

    #[account(mut, has_one = pool)]
    pub member_account: Account<'info, MemberAccount>,
}

pub fn handler(ctx: Context<MarkMissed>) -> Result<()> {
    let pool = &ctx.accounts.pool;
    let member_account = &mut ctx.accounts.member_account;

    assert_pool_active(pool)?;
    require!(
        member_account.last_contribution_cycle != pool.current_cycle,
        ThreequbError::AlreadyContributed
    );

    member_account.missed_cycles = member_account.missed_cycles
        .checked_add(1)
        .ok_or(ThreequbError::MathOverflow)?;

    Ok(())
}
