use crate::errors::ThreequbError;
use anchor_lang::prelude::*;

pub fn calculate_fee(amount: u64, fee_bps: u16) -> Result<u64> {
    amount
        .checked_mul(fee_bps as u64)
        .ok_or(ThreequbError::MathOverflow)?
        .checked_div(10_000)
        .ok_or(ThreequbError::MathOverflow.into())
}

pub fn calculate_payout(contribution: u64, members: u8, fee_bps: u16) -> Result<u64> {
    let gross = contribution
        .checked_mul(members as u64)
        .ok_or(ThreequbError::MathOverflow)?;
    let fee = calculate_fee(gross, fee_bps)?;
    gross.checked_sub(fee).ok_or(ThreequbError::MathOverflow.into())
}

pub fn select_winner_index(seed: &[u8; 32], eligible_count: u8) -> u8 {
    let mut hash: u64 = 0;
    for (i, &byte) in seed.iter().enumerate().take(8) {
        hash |= (byte as u64) << (i * 8);
    }
    (hash % eligible_count as u64) as u8
}
