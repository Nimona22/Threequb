use anchor_lang::prelude::*;
use anchor_spl::token::{self, Token, TokenAccount, Transfer};
use crate::state::pool::PoolAccount;
use crate::state::vault::VaultAccount;
use crate::state::config::ProtocolConfig;
use crate::errors::ThreequbError;
use crate::events::FeesWithdrawn;

#[derive(Accounts)]
pub struct WithdrawFees<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,

    #[account(has_one = authority, seeds = [b"config"], bump = config.bump)]
    pub config: Account<'info, ProtocolConfig>,

    #[account(mut)]
    pub pool: Account<'info, PoolAccount>,

    #[account(seeds = [b"vault", pool.key().as_ref()], bump = vault.bump)]
    pub vault: Account<'info, VaultAccount>,

    #[account(mut, seeds = [b"fee_vault", pool.key().as_ref()], bump)]
    pub fee_vault: Account<'info, TokenAccount>,

    #[account(mut)]
    pub treasury_usdc: Account<'info, TokenAccount>,

    pub token_program: Program<'info, Token>,
}

pub fn handler(ctx: Context<WithdrawFees>, amount: u64) -> Result<()> {
    require!(ctx.accounts.config.authority == ctx.accounts.authority.key(), ThreequbError::FeeWithdrawalUnauthorized);

    let pool_key = ctx.accounts.pool.key();
    let seeds = &[b"vault", pool_key.as_ref(), &[ctx.accounts.vault.bump]];
    let signer = &[&seeds[..]];

    let cpi_accounts = Transfer {
        from: ctx.accounts.fee_vault.to_account_info(),
        to: ctx.accounts.treasury_usdc.to_account_info(),
        authority: ctx.accounts.vault.to_account_info(),
    };
    token::transfer(
        CpiContext::new_with_signer(ctx.accounts.token_program.to_account_info(), cpi_accounts, signer),
        amount,
    )?;

    emit!(FeesWithdrawn {
        treasury: ctx.accounts.authority.key(),
        amount,
        withdrawn_at: Clock::get()?.unix_timestamp,
    });

    Ok(())
}
