use anchor_lang::prelude::*;
use crate::state::pool::PoolAccount;
use crate::state::cycle::CycleAccount;
use crate::state::member::MemberAccount;
use crate::utils::math::select_winner_index;
use crate::utils::validation::assert_pool_active;
use crate::events::WinnerSelected;
use crate::errors::ThreequbError;
use crate::random::RandomnessAccount;

#[derive(Accounts)]
pub struct SelectWinner<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,

    #[account(mut, has_one = authority)]
    pub pool: Account<'info, PoolAccount>,

    #[account(
        init,
        payer = authority,
        space = CycleAccount::LEN,
        seeds = [b"cycle", pool.key().as_ref(), pool.current_cycle.to_le_bytes().as_ref()],
        bump
    )]
    pub cycle_account: Account<'info, CycleAccount>,

    #[account(
        seeds = [b"randomness", pool.key().as_ref(), pool.current_cycle.to_le_bytes().as_ref()],
        bump = randomness.bump
    )]
    pub randomness: Account<'info, RandomnessAccount>,

    /// CHECK: winner account validated by index logic
    pub winner_account: Account<'info, MemberAccount>,

    pub system_program: Program<'info, System>,
}

pub fn handler(ctx: Context<SelectWinner>, eligible_members: Vec<u8>) -> Result<()> {
    let pool = &mut ctx.accounts.pool;
    let randomness = &ctx.accounts.randomness;
    let cycle_account = &mut ctx.accounts.cycle_account;
    let clock = Clock::get()?;

    assert_pool_active(pool)?;
    require!(randomness.is_fulfilled, ThreequbError::RandomnessNotFulfilled);
    require!(!eligible_members.is_empty(), ThreequbError::NoEligibleWinners);

    let winner_pos = select_winner_index(&randomness.seed, eligible_members.len() as u8);
    let winner_index = eligible_members[winner_pos as usize];

    let payout_amount = pool.contribution_amount
        .checked_mul(pool.current_members as u64)
        .ok_or(ThreequbError::MathOverflow)?;

    cycle_account.pool = pool.key();
    cycle_account.cycle_index = pool.current_cycle;
    cycle_account.winner = ctx.accounts.winner_account.member;
    cycle_account.winner_index = winner_index;
    cycle_account.payout_amount = payout_amount;
    cycle_account.contributions_received = 0;
    cycle_account.started_at = clock.unix_timestamp;
    cycle_account.finalized_at = 0;
    cycle_account.is_finalized = false;
    cycle_account.randomness_seed = randomness.seed;
    cycle_account.bump = ctx.bumps.cycle_account;

    pool.winner_index = winner_index;

    emit!(WinnerSelected {
        pool: pool.key(),
        cycle: pool.current_cycle,
        winner: ctx.accounts.winner_account.member,
        winner_index,
        payout_amount,
    });

    Ok(())
}
