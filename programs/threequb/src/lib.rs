use anchor_lang::prelude::*;

pub mod errors;
pub mod events;
pub mod state;
pub mod instructions;
pub mod utils;
pub mod random;

use instructions::pool::*;
use instructions::contributions::*;
use instructions::payouts::*;
use instructions::collateral::*;
use instructions::members::*;
use instructions::admin::*;

declare_id!("4GHCmDmAk6zo499fyq4unQZ6F7vaA6tCMoH8N1eXyyiM");

#[program]
pub mod threequb {
    use super::*;

    pub fn create_pool(
        ctx: Context<CreatePool>,
        pool_id: u64,
        max_members: u8,
        contribution_amount: u64,
        collateral_amount: u64,
        cycle_duration: i64,
    ) -> Result<()> {
        instructions::pool::create_pool::handler(ctx, pool_id, max_members, contribution_amount, collateral_amount, cycle_duration)
    }

    pub fn join_pool(ctx: Context<JoinPool>) -> Result<()> {
        instructions::pool::join_pool::handler(ctx)
    }

    pub fn activate_pool(ctx: Context<ActivatePool>) -> Result<()> {
        instructions::pool::activate_pool::handler(ctx)
    }

    pub fn close_pool(ctx: Context<ClosePool>) -> Result<()> {
        instructions::pool::close_pool::handler(ctx)
    }

    pub fn contribute(ctx: Context<Contribute>) -> Result<()> {
        instructions::contributions::contribute::handler(ctx)
    }

    pub fn pay_now(ctx: Context<PayNow>) -> Result<()> {
        instructions::contributions::pay_now::handler(ctx)
    }

    pub fn mark_missed(ctx: Context<MarkMissed>) -> Result<()> {
        instructions::contributions::mark_missed::handler(ctx)
    }

    pub fn select_winner(ctx: Context<SelectWinner>, eligible_members: Vec<u8>) -> Result<()> {
        instructions::payouts::select_winner::handler(ctx, eligible_members)
    }

    pub fn claim_payout(ctx: Context<ClaimPayout>) -> Result<()> {
        instructions::payouts::claim_payout::handler(ctx)
    }

    pub fn finalize_cycle(ctx: Context<FinalizeCycle>) -> Result<()> {
        instructions::payouts::finalize_cycle::handler(ctx)
    }

    pub fn lock_collateral(ctx: Context<LockCollateral>) -> Result<()> {
        instructions::collateral::lock_collateral::handler()
    }

    pub fn slash_collateral(ctx: Context<SlashCollateral>) -> Result<()> {
        instructions::collateral::slash_collateral::handler(ctx)
    }

    pub fn release_collateral(ctx: Context<ReleaseCollateral>) -> Result<()> {
        instructions::collateral::release_collateral::handler(ctx)
    }

    pub fn mark_default(ctx: Context<MarkDefault>) -> Result<()> {
        instructions::members::mark_default::handler(ctx)
    }

    pub fn replace_member(ctx: Context<ReplaceMember>) -> Result<()> {
        instructions::members::replace_member::handler(ctx)
    }

    pub fn update_config(
        ctx: Context<UpdateConfig>,
        fee_bps: u16,
        max_pool_size: u8,
        min_reputation_public: u16,
        collateral_ratio: u8,
        insurance_enabled: bool,
    ) -> Result<()> {
        instructions::admin::update_config::handler(ctx, fee_bps, max_pool_size, min_reputation_public, collateral_ratio, insurance_enabled)
    }

    pub fn withdraw_fees(ctx: Context<WithdrawFees>, amount: u64) -> Result<()> {
        instructions::admin::withdraw_fees::handler(ctx, amount)
    }
}
