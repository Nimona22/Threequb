use anchor_lang::prelude::*;
use anchor_spl::token::{self, Token, TokenAccount, Transfer};
use crate::state::pool::PoolAccount;
use crate::state::member::{MemberAccount, MemberStatus};
use crate::state::cycle::CycleAccount;
use crate::state::vault::VaultAccount;
use crate::utils::validation::assert_pool_active;
use crate::events::PayoutClaimed;
use crate::errors::ThreequbError;

#[derive(Accounts)]
pub struct ClaimPayout<'info> {
    #[account(mut)]
    pub winner: Signer<'info>,

    #[account(mut)]
    pub pool: Account<'info, PoolAccount>,

    #[account(
        mut,
        seeds = [b"member", pool.key().as_ref(), winner.key().as_ref()],
        bump = member_account.bump,
        has_one = pool,
    )]
    pub member_account: Account<'info, MemberAccount>,

    #[account(
        mut,
        seeds = [b"cycle", pool.key().as_ref(), pool.current_cycle.to_le_bytes().as_ref()],
        bump = cycle_account.bump
    )]
    pub cycle_account: Account<'info, CycleAccount>,

    #[account(
        seeds = [b"vault", pool.key().as_ref()],
        bump = vault.bump
    )]
    pub vault: Account<'info, VaultAccount>,

    #[account(
        mut,
        seeds = [b"contribution_vault", pool.key().as_ref()],
        bump
    )]
    pub contribution_vault: Account<'info, TokenAccount>,

    #[account(mut)]
    pub winner_usdc: Account<'info, TokenAccount>,

    pub token_program: Program<'info, Token>,
}

pub fn handler(ctx: Context<ClaimPayout>) -> Result<()> {
    let pool = &ctx.accounts.pool;
    let member_account = &mut ctx.accounts.member_account;
    let cycle_account = &ctx.accounts.cycle_account;

    assert_pool_active(pool)?;
    require!(member_account.status == MemberStatus::Active, ThreequbError::MemberNotActive);
    require!(!member_account.has_received_payout, ThreequbError::AlreadyReceivedPayout);
    require!(
        member_account.member_index == cycle_account.winner_index,
        ThreequbError::Unauthorized
    );
    require!(!cycle_account.is_finalized, ThreequbError::CycleAlreadyFinalized);

    let payout = cycle_account.payout_amount;
    let pool_key = pool.key();
    let seeds = &[b"vault", pool_key.as_ref(), &[ctx.accounts.vault.bump]];
    let signer = &[&seeds[..]];

    let cpi_accounts = Transfer {
        from: ctx.accounts.contribution_vault.to_account_info(),
        to: ctx.accounts.winner_usdc.to_account_info(),
        authority: ctx.accounts.vault.to_account_info(),
    };
    token::transfer(
        CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            cpi_accounts,
            signer,
        ),
        payout,
    )?;

    member_account.has_received_payout = true;

    emit!(PayoutClaimed {
        pool: pool.key(),
        member: ctx.accounts.winner.key(),
        cycle: pool.current_cycle,
        amount: payout,
    });

    Ok(())
}
