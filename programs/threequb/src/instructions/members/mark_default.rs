use anchor_lang::prelude::*;
use crate::state::pool::PoolAccount;
use crate::state::member::{MemberAccount, MemberStatus};
use crate::utils::validation::assert_pool_active;
use crate::errors::ThreequbError;

#[derive(Accounts)]
pub struct MarkDefault<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,

    #[account(mut, has_one = authority)]
    pub pool: Account<'info, PoolAccount>,

    #[account(mut, has_one = pool)]
    pub member_account: Account<'info, MemberAccount>,
}

pub fn handler(ctx: Context<MarkDefault>) -> Result<()> {
    let pool = &ctx.accounts.pool;
    let member_account = &mut ctx.accounts.member_account;

    assert_pool_active(pool)?;
    require!(member_account.status == MemberStatus::Active, ThreequbError::MemberNotActive);

    member_account.status = MemberStatus::Defaulted;
    member_account.has_received_payout = false;

    Ok(())
}
