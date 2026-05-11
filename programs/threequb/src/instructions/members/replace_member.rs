use anchor_lang::prelude::*;
use anchor_spl::token::{self, Token, TokenAccount, Transfer};
use crate::state::pool::PoolAccount;
use crate::state::member::{MemberAccount, MemberStatus};
use crate::errors::ThreequbError;
use crate::events::MemberReplaced;

#[derive(Accounts)]
pub struct ReplaceMember<'info> {
    #[account(mut)]
    pub new_member: Signer<'info>,

    #[account(mut)]
    pub pool: Account<'info, PoolAccount>,

    #[account(mut, has_one = pool)]
    pub old_member_account: Account<'info, MemberAccount>,

    #[account(
        init,
        payer = new_member,
        space = MemberAccount::LEN,
        seeds = [b"member", pool.key().as_ref(), new_member.key().as_ref()],
        bump
    )]
    pub new_member_account: Account<'info, MemberAccount>,

    #[account(mut, seeds = [b"collateral_vault", pool.key().as_ref()], bump)]
    pub collateral_vault: Account<'info, TokenAccount>,

    #[account(mut)]
    pub new_member_usdc: Account<'info, TokenAccount>,

    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
}

pub fn handler(ctx: Context<ReplaceMember>) -> Result<()> {
    let pool = &ctx.accounts.pool;
    let old_member = &mut ctx.accounts.old_member_account;

    require!(old_member.status == MemberStatus::Defaulted, ThreequbError::MemberNotActive);

    // New member deposits full collateral
    let cpi_accounts = Transfer {
        from: ctx.accounts.new_member_usdc.to_account_info(),
        to: ctx.accounts.collateral_vault.to_account_info(),
        authority: ctx.accounts.new_member.to_account_info(),
    };
    token::transfer(
        CpiContext::new(ctx.accounts.token_program.to_account_info(), cpi_accounts),
        pool.collateral_amount,
    )?;

    let new_member = &mut ctx.accounts.new_member_account;
    new_member.pool = pool.key();
    new_member.member = ctx.accounts.new_member.key();
    new_member.member_index = old_member.member_index;
    new_member.status = MemberStatus::Active;
    new_member.has_received_payout = old_member.has_received_payout;
    new_member.collateral_locked = pool.collateral_amount;
    new_member.total_contributed = old_member.total_contributed;
    new_member.missed_cycles = 0;
    new_member.last_contribution_cycle = old_member.last_contribution_cycle;
    new_member.joined_at = Clock::get()?.unix_timestamp;
    new_member.bump = ctx.bumps.new_member_account;

    old_member.status = MemberStatus::Replaced;

    emit!(MemberReplaced {
        pool: pool.key(),
        old_member: old_member.member,
        new_member: ctx.accounts.new_member.key(),
        collateral_deposited: pool.collateral_amount,
    });

    Ok(())
}
