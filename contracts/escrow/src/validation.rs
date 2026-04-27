#![no_std]
use soroban_sdk::Env;
use crate::EscrowError;

pub fn validate_amount(amount: i128) -> Result<(), EscrowError> {
    if amount <= 0 {
        return Err(EscrowError::InvalidAmount);
    }
    Ok(())
}

pub fn validate_release_time(env: &Env, release_time: u64) -> Result<(), EscrowError> {
    if release_time <= env.ledger().timestamp() {
        return Err(EscrowError::InvalidReleaseTime);
    }
    Ok(())
}
