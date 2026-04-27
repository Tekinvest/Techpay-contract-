#![no_std]
use soroban_sdk::contracterror;

/// Shared error codes across all Techpay contracts.
#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum TechpayError {
    Unauthorized = 1,
    InvalidAmount = 2,
    InvalidTimestamp = 3,
    AlreadySettled = 4,
    NotInitialized = 5,
    ConditionNotMet = 6,
}
