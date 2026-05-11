use anchor_lang::prelude::*;
use anchor_spl::token::{self, Token, TokenAccount, Transfer};
use crate::state::pool::{PoolAccount, PoolState};
use crate::state::member::{MemberAccount, MemberStatus};
use crate::utils::validation::assert_pool_open;
use crate::events::MemberJoined;
use crate::errors::ThreequbError;

#[derive(Accounts)]
pub struct JoinPool<'info> {
    #[account(mut)]
    pub member: Signer<'info>,

    #[account(mut)]
    pub pool: Account<'info, PoolAccount>,

    #[account(
        init,
        payer = member,
        space = MemberAccount::LEN,
        seeds = [b"member", pool.key().as_ref(), member.key().as_ref()],
        bump
    )]
    pub member_account: Account<'info, MemberAccount>,

    #[account(
        mut,
        seeds = [b"collateral_vault", pool.key().as_ref()],
        bump
    )]
    pub collateral_vault: Account<'info, TokenAccount>,

    #[account(mut)]
    pub member_usdc: Account<'info, TokenAccount>,

    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
}

pub fn handler(ctx: Context<JoinPool>) -> Result<()> {
    let pool = &mut ctx.accounts.pool;

    assert_pool_open(pool)?;
    require!(pool.current_members < pool.max_members, ThreequbError::PoolFull);

    // Transfer collateral from member to collateral vault
    let cpi_accounts = Transfer {
        from: ctx.accounts.member_usdc.to_account_info(),
        to: ctx.accounts.collateral_vault.to_account_info(),
        authority: ctx.accounts.member.to_account_info(),
    };
    let cpi_ctx = CpiContext::new(ctx.accounts.token_program.to_account_info(), cpi_accounts);
    token::transfer(cpi_ctx, pool.collateral_amount)?;

    let member_index = pool.current_members;
    pool.current_members = pool.current_members.checked_add(1).ok_or(ThreequbError::MathOverflow)?;

    // Auto-activate when full
    if pool.current_members == pool.max_members {
        pool.state = PoolState::Active;
        pool.activated_at = Clock::get()?.unix_timestamp;
    }

    let member_account = &mut ctx.accounts.member_account;
    member_account.pool = pool.key();
    member_account.member = ctx.accounts.member.key();
    member_account.member_index = member_index;
    member_account.status = MemberStatus::Active;
    member_account.has_received_payout = false;
    member_account.collateral_locked = pool.collateral_amount;
    member_account.total_contributed = 0;
    member_account.missed_cycles = 0;
    member_account.last_contribution_cycle = 255; // sentinel: never contributed
    member_account.joined_at = Clock::get()?.unix_timestamp;
    member_account.bump = ctx.bumps.member_account;

    emit!(MemberJoined {
        pool: pool.key(),
        member: ctx.accounts.member.key(),
        member_index,
        collateral_locked: pool.collateral_amount,
    });

    Ok(())
}
