#![no_std]
use soroban_sdk::{symbol_short, Env};
use crate::EscrowData;

pub fn emit_locked(env: &Env, data: &EscrowData) {
    env.events().publish(
        (symbol_short!("LOCKED"), data.payer.clone()),
        (data.receiver.clone(), data.amount),
    );
}

pub fn emit_released(env: &Env, data: &EscrowData) {
    env.events().publish(
        (symbol_short!("RELEASED"), data.receiver.clone()),
        data.amount,
    );
}

pub fn emit_refunded(env: &Env, data: &EscrowData) {
    env.events().publish(
        (symbol_short!("REFUNDED"), data.payer.clone()),
        data.amount,
    );
}
