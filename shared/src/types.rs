#![no_std]
use soroban_sdk::contracttype;

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PaymentStatus {
    Pending,
    Released,
    Refunded,
    Expired,
}

#[contracttype]
#[derive(Clone)]
pub struct Party {
    pub address: soroban_sdk::Address,
    pub amount: i128,
}
