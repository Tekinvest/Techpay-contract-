#![no_std]
use soroban_sdk::{symbol_short, Env};
use crate::{EscrowData, EscrowError};

const KEY: soroban_sdk::Symbol = soroban_sdk::symbol_short!("ESCROW");

pub fn save_escrow(env: &Env, data: &EscrowData) {
    env.storage().instance().set(&KEY, data);
}

pub fn load_escrow(env: &Env) -> Result<EscrowData, EscrowError> {
    env.storage()
        .instance()
        .get(&KEY)
        .ok_or(EscrowError::NotInitialized)
}

pub use EscrowData as EscrowState;
