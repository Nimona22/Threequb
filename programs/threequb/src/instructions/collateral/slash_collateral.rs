use anchor_lang::prelude::*;
use anchor_spl::token::{self, Token, TokenAccount, Transfer};
use crate::state::pool::PoolAccount;
use crate::state::member::{MemberAccount, MemberStatus};
use crate::state::vault::VaultAccount;
use crate::errors::ThreequbError;
use crate::events::MemberDefaulted;

#[derive(Accounts)]
pub struct SlashCollateral<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,

    #[account(mut, has_one = authority)]
    pub pool: Account<'info, PoolAccount>,

    #[account(mut, has_one = pool)]
    pub member_account: Account<'info, MemberAccount>,

    #[account(seeds = [b"vault", pool.key().as_ref()], bump = vault.bump)]
    pub vault: Account<'info, VaultAccount>,

    #[account(mut, seeds = [b"collateral_vault", pool.key().as_ref()], bump)]
    pub collateral_vault: Account<'info, TokenAccount>,

    #[account(mut, seeds = [b"fee_vault", pool.key().as_ref()], bump)]
    pub fee_vault: Account<'info, TokenAccount>,

    pub token_program: Program<'info, Token>,
}

pub fn handler(ctx: Context<SlashCollateral>) -> Result<()> {
    let pool = &ctx.accounts.pool;
    let member_account = &mut ctx.accounts.member_account;

    require!(member_account.status == MemberStatus::Defaulted, ThreequbError::MemberNotActive);

    let slash_amount = member_account.collateral_locked;
    let pool_key = pool.key();
    let seeds = &[b"vault", pool_key.as_ref(), &[ctx.accounts.vault.bump]];
    let signer = &[&seeds[..]];

    let cpi_accounts = Transfer {
        from: ctx.accounts.collateral_vault.to_account_info(),
        to: ctx.accounts.fee_vault.to_account_info(),
        authority: ctx.accounts.vault.to_account_info(),
    };
    token::transfer(
        CpiContext::new_with_signer(ctx.accounts.token_program.to_account_info(), cpi_accounts, signer),
        slash_amount,
    )?;

    member_account.collateral_locked = 0;

    emit!(MemberDefaulted {
        pool: pool.key(),
        member: member_account.member,
        cycle: pool.current_cycle,
        collateral_slashed: slash_amount,
    });

    Ok(())
}
