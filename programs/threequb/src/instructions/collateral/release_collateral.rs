use anchor_lang::prelude::*;
use anchor_spl::token::{self, Token, TokenAccount, Transfer};
use crate::state::pool::{PoolAccount, PoolState};
use crate::state::member::MemberAccount;
use crate::state::vault::VaultAccount;
use crate::errors::ThreequbError;
use crate::events::CollateralReleased;

#[derive(Accounts)]
pub struct ReleaseCollateral<'info> {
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

    #[account(seeds = [b"vault", pool.key().as_ref()], bump = vault.bump)]
    pub vault: Account<'info, VaultAccount>,

    #[account(mut, seeds = [b"collateral_vault", pool.key().as_ref()], bump)]
    pub collateral_vault: Account<'info, TokenAccount>,

    #[account(mut)]
    pub member_usdc: Account<'info, TokenAccount>,

    pub token_program: Program<'info, Token>,
}

pub fn handler(ctx: Context<ReleaseCollateral>) -> Result<()> {
    let pool = &ctx.accounts.pool;
    let member_account = &mut ctx.accounts.member_account;

    require!(pool.state == PoolState::Open, ThreequbError::PoolNotOpen);

    let amount = member_account.collateral_locked;
    let pool_key = pool.key();
    let seeds = &[b"vault", pool_key.as_ref(), &[ctx.accounts.vault.bump]];
    let signer = &[&seeds[..]];

    let cpi_accounts = Transfer {
        from: ctx.accounts.collateral_vault.to_account_info(),
        to: ctx.accounts.member_usdc.to_account_info(),
        authority: ctx.accounts.vault.to_account_info(),
    };
    token::transfer(
        CpiContext::new_with_signer(ctx.accounts.token_program.to_account_info(), cpi_accounts, signer),
        amount,
    )?;

    member_account.collateral_locked = 0;

    emit!(CollateralReleased {
        pool: pool.key(),
        member: ctx.accounts.member.key(),
        amount,
    });

    Ok(())
}
