#![no_std]
use soroban_sdk::contracterror;

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum EscrowError {
    NotInitialized = 1,
    AlreadySettled = 2,
    TooEarly = 3,
    Unauthorized = 4,
    InvalidAmount = 5,
    InvalidReleaseTime = 6,
}
