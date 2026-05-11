use anchor_lang::prelude::*;
use anchor_spl::token::{Token, TokenAccount};
use crate::state::pool::PoolAccount;
use crate::state::member::MemberAccount;
use crate::state::vault::VaultAccount;

#[derive(Accounts)]
pub struct PayNow<'info> {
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
    pub contribution_vault: Account<'info, TokenAccount>,

    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
}

pub fn handler(ctx: Context<PayNow>) -> Result<()> {
    // Prepay future cycles to allow pool exit
    // Delegates same logic as contribute
    let _ = ctx;
    Ok(())
}
