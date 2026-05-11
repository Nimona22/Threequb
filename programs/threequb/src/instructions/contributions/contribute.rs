use anchor_lang::prelude::*;
use anchor_spl::token::{self, Token, TokenAccount, Transfer};
use crate::state::pool::PoolAccount;
use crate::state::member::{MemberAccount, MemberStatus};
use crate::utils::validation::assert_pool_active;
use crate::utils::math::calculate_fee;
use crate::utils::constants::FEE_BPS;
use crate::events::ContributionMade;
use crate::errors::ThreequbError;

#[derive(Accounts)]
pub struct Contribute<'info> {
    #[account(mut)]
    pub member: Signer<'info>,

    #[account(mut)]
    pub pool: Account<'info, PoolAccount>,

    #[account(
        mut,
        seeds = [b"member", pool.key().as_ref(), member.key().as_ref()],
        bump = member_account.bump,
        has_one = pool,
    )]
    pub member_account: Account<'info, MemberAccount>,

    #[account(mut)]
    pub member_usdc: Account<'info, TokenAccount>,

    #[account(
        mut,
        seeds = [b"contribution_vault", pool.key().as_ref()],
        bump
    )]
    pub contribution_vault: Account<'info, TokenAccount>,

    #[account(
        mut,
        seeds = [b"fee_vault", pool.key().as_ref()],
        bump
    )]
    pub fee_vault: Account<'info, TokenAccount>,

    pub token_program: Program<'info, Token>,
}

pub fn handler(ctx: Context<Contribute>) -> Result<()> {
    let pool = &mut ctx.accounts.pool;
    let member_account = &mut ctx.accounts.member_account;

    assert_pool_active(pool)?;
    require!(member_account.status == MemberStatus::Active, ThreequbError::MemberNotActive);
    require!(
        member_account.last_contribution_cycle != pool.current_cycle,
        ThreequbError::AlreadyContributed
    );

    let amount = pool.contribution_amount;
    let fee = calculate_fee(amount, FEE_BPS)?;
    let net = amount.checked_sub(fee).ok_or(ThreequbError::MathOverflow)?;

    // Transfer net to contribution vault
    let cpi_accounts = Transfer {
        from: ctx.accounts.member_usdc.to_account_info(),
        to: ctx.accounts.contribution_vault.to_account_info(),
        authority: ctx.accounts.member.to_account_info(),
    };
    token::transfer(
        CpiContext::new(ctx.accounts.token_program.to_account_info(), cpi_accounts),
        net,
    )?;

    // Transfer fee to fee vault
    let fee_accounts = Transfer {
        from: ctx.accounts.member_usdc.to_account_info(),
        to: ctx.accounts.fee_vault.to_account_info(),
        authority: ctx.accounts.member.to_account_info(),
    };
    token::transfer(
        CpiContext::new(ctx.accounts.token_program.to_account_info(), fee_accounts),
        fee,
    )?;

    member_account.last_contribution_cycle = pool.current_cycle;
    member_account.total_contributed = member_account.total_contributed
        .checked_add(amount)
        .ok_or(ThreequbError::MathOverflow)?;
    pool.total_contributed = pool.total_contributed
        .checked_add(amount)
        .ok_or(ThreequbError::MathOverflow)?;

    emit!(ContributionMade {
        pool: pool.key(),
        member: ctx.accounts.member.key(),
        cycle: pool.current_cycle,
        amount,
        fee,
    });

    Ok(())
}
