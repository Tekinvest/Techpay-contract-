#![cfg(test)]
use soroban_sdk::{testutils::{Address as _, Ledger}, Address, Env};
use crate::{EscrowContract, EscrowContractClient, EscrowError};

fn setup() -> (Env, Address, Address, Address) {
    let env = Env::default();
    env.mock_all_auths();
    let payer = Address::generate(&env);
    let receiver = Address::generate(&env);
    let token = env.register_stellar_asset_contract_v2(payer.clone()).address();
    (env, payer, receiver, token)
}

#[test]
fn test_lock_and_release() {
    let (env, payer, receiver, token) = setup();
    let contract_id = env.register_contract(None, EscrowContract);
    let client = EscrowContractClient::new(&env, &contract_id);

    env.ledger().set_timestamp(1000);
    client.lock_funds(&payer, &receiver, &token, &1000, &2000);

    env.ledger().set_timestamp(2001);
    client.release_funds(&receiver);

    let state = client.get_state();
    assert!(state.released);
}

#[test]
fn test_release_too_early_fails() {
    let (env, payer, receiver, token) = setup();
    let contract_id = env.register_contract(None, EscrowContract);
    let client = EscrowContractClient::new(&env, &contract_id);

    env.ledger().set_timestamp(1000);
    client.lock_funds(&payer, &receiver, &token, &1000, &2000);

    env.ledger().set_timestamp(1500);
    let result = client.try_release_funds(&receiver);
    assert_eq!(result, Err(Ok(EscrowError::TooEarly)));
}

#[test]
fn test_refund() {
    let (env, payer, receiver, token) = setup();
    let contract_id = env.register_contract(None, EscrowContract);
    let client = EscrowContractClient::new(&env, &contract_id);

    env.ledger().set_timestamp(1000);
    client.lock_funds(&payer, &receiver, &token, &1000, &2000);
    client.refund_funds(&payer);

    let state = client.get_state();
    assert!(state.refunded);
}
