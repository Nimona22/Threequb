use anchor_lang::prelude::*;
use anchor_spl::token::{Token, TokenAccount};
use crate::state::pool::PoolAccount;
use crate::state::member::MemberAccount;
use crate::state::vault::VaultAccount;

#[derive(Accounts)]
pub struct LockCollateral<'info> {
    #[account(mut)]
    pub member: Signer<'info>,

    #[account(mut)]
    pub pool: Account<'info, PoolAccount>,

    #[account(
        mut,
        seeds = [b"member", pool.key().as_ref(), member.key().as_ref()],
        bump = member_account.bump
    )]
    pub member_account: Account<'info, MemberAccount>,

    #[account(
        mut,
        seeds = [b"vault", pool.key().as_ref()],
        bump = vault.bump
    )]
    pub vault: Account<'info, VaultAccount>,

    #[account(mut)]
    pub member_token_account: Account<'info, TokenAccount>,

    #[account(mut)]
    pub collateral_vault: Account<'info, TokenAccount>,

    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
}

pub fn handler() -> Result<()> {
    // Collateral locking happens atomically inside join_pool instruction.
    // No separate call needed. This is intentional by design.
    Ok(())
}
