use anchor_lang::prelude::*;
use anchor_spl::token::{Mint, Token, TokenAccount};
use crate::state::pool::{PoolAccount, PoolState};
use crate::state::vault::VaultAccount;
use crate::utils::validation::*;
use crate::utils::constants::MAX_POOL_SIZE;
use crate::events::PoolCreated;
use crate::errors::ThreequbError;

#[derive(Accounts)]
#[instruction(pool_id: u64)]
pub struct CreatePool<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,

    #[account(
        init,
        payer = authority,
        space = PoolAccount::LEN,
        seeds = [b"pool", authority.key().as_ref(), pool_id.to_le_bytes().as_ref()],
        bump
    )]
    pub pool: Account<'info, PoolAccount>,

    #[account(
        init,
        payer = authority,
        space = VaultAccount::LEN,
        seeds = [b"vault", pool.key().as_ref()],
        bump
    )]
    pub vault: Account<'info, VaultAccount>,

    #[account(
        init,
        payer = authority,
        token::mint = usdc_mint,
        token::authority = vault,
        seeds = [b"contribution_vault", pool.key().as_ref()],
        bump
    )]
    pub contribution_vault: Account<'info, TokenAccount>,

    #[account(
        init,
        payer = authority,
        token::mint = usdc_mint,
        token::authority = vault,
        seeds = [b"collateral_vault", pool.key().as_ref()],
        bump
    )]
    pub collateral_vault: Account<'info, TokenAccount>,

    #[account(
        init,
        payer = authority,
        token::mint = usdc_mint,
        token::authority = vault,
        seeds = [b"fee_vault", pool.key().as_ref()],
        bump
    )]
    pub fee_vault: Account<'info, TokenAccount>,

    pub usdc_mint: Account<'info, Mint>,
    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
    pub rent: Sysvar<'info, Rent>,
}

pub fn handler(
    ctx: Context<CreatePool>,
    pool_id: u64,
    max_members: u8,
    contribution_amount: u64,
    collateral_amount: u64,
    cycle_duration: i64,
) -> Result<()> {
    assert_max_members(max_members)?;
    assert_contribution_amount(contribution_amount)?;
    assert_collateral_amount(collateral_amount, contribution_amount)?;

    let pool = &mut ctx.accounts.pool;
    let vault = &mut ctx.accounts.vault;
    let clock = Clock::get()?;

    pool.authority = ctx.accounts.authority.key();
    pool.pool_id = pool_id;
    pool.contribution_amount = contribution_amount;
    pool.collateral_amount = collateral_amount;
    pool.max_members = max_members;
    pool.current_members = 0;
    pool.cycle_duration = cycle_duration;
    pool.state = PoolState::Open;
    pool.current_cycle = 0;
    pool.winner_index = 0;
    pool.total_contributed = 0;
    pool.created_at = clock.unix_timestamp;
    pool.activated_at = 0;
    pool.usdc_mint = ctx.accounts.usdc_mint.key();
    pool.vault = vault.key();
    pool.bump = ctx.bumps.pool;

    vault.pool = pool.key();
    vault.contribution_vault = ctx.accounts.contribution_vault.key();
    vault.collateral_vault = ctx.accounts.collateral_vault.key();
    vault.fee_vault = ctx.accounts.fee_vault.key();
    vault.total_contributions = 0;
    vault.total_collateral = 0;
    vault.total_fees = 0;
    vault.bump = ctx.bumps.vault;

    emit!(PoolCreated {
        pool: pool.key(),
        authority: ctx.accounts.authority.key(),
        max_members,
        contribution_amount,
        collateral_amount,
    });

    Ok(())
}
