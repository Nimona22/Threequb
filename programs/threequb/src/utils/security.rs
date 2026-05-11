use crate::errors::ThreequbError;
use anchor_lang::prelude::*;

pub fn assert_signer(signer: &Pubkey, expected: &Pubkey) -> Result<()> {
    require!(signer == expected, ThreequbError::Unauthorized);
    Ok(())
}

pub fn assert_no_double_payout(has_received: bool) -> Result<()> {
    require!(!has_received, ThreequbError::AlreadyReceivedPayout);
    Ok(())
}

pub fn assert_no_double_contribution(last_cycle: u8, current_cycle: u8) -> Result<()> {
    require!(last_cycle != current_cycle, ThreequbError::AlreadyContributed);
    Ok(())
}

pub fn assert_member_active(status: &crate::state::member::MemberStatus) -> Result<()> {
    require!(
        *status == crate::state::member::MemberStatus::Active,
        ThreequbError::MemberNotActive
    );
    Ok(())
}
