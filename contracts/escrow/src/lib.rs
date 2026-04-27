#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, token, Address, Env, Symbol};

mod errors;
mod events;
mod state;
mod validation;

pub use errors::EscrowError;
pub use state::EscrowState;

#[contracttype]
#[derive(Clone)]
pub struct EscrowData {
    pub payer: Address,
    pub receiver: Address,
    pub amount: i128,
    pub token: Address,
    pub release_time: u64,
    pub released: bool,
    pub refunded: bool,
}

#[contract]
pub struct EscrowContract;

#[contractimpl]
impl EscrowContract {
    /// Lock funds into escrow.
    pub fn lock_funds(
        env: Env,
        payer: Address,
        receiver: Address,
        token: Address,
        amount: i128,
        release_time: u64,
    ) -> Result<(), EscrowError> {
        payer.require_auth();
        validation::validate_amount(amount)?;
        validation::validate_release_time(&env, release_time)?;

        let data = EscrowData {
            payer: payer.clone(),
            receiver,
            amount,
            token: token.clone(),
            release_time,
            released: false,
            refunded: false,
        };

        state::save_escrow(&env, &data);
        token::Client::new(&env, &token).transfer(&payer, &env.current_contract_address(), &amount);
        events::emit_locked(&env, &data);
        Ok(())
    }

    /// Release funds to receiver.
    pub fn release_funds(env: Env, caller: Address) -> Result<(), EscrowError> {
        caller.require_auth();
        let mut data = state::load_escrow(&env)?;

        if data.released || data.refunded {
            return Err(EscrowError::AlreadySettled);
        }
        if env.ledger().timestamp() < data.release_time {
            return Err(EscrowError::TooEarly);
        }

        data.released = true;
        state::save_escrow(&env, &data);
        token::Client::new(&env, &data.token)
            .transfer(&env.current_contract_address(), &data.receiver, &data.amount);
        events::emit_released(&env, &data);
        Ok(())
    }

    /// Refund funds to payer.
    pub fn refund_funds(env: Env, caller: Address) -> Result<(), EscrowError> {
        caller.require_auth();
        let mut data = state::load_escrow(&env)?;

        if data.released || data.refunded {
            return Err(EscrowError::AlreadySettled);
        }
        // Only payer can refund before release time
        if caller != data.payer {
            return Err(EscrowError::Unauthorized);
        }

        data.refunded = true;
        state::save_escrow(&env, &data);
        token::Client::new(&env, &data.token)
            .transfer(&env.current_contract_address(), &data.payer, &data.amount);
        events::emit_refunded(&env, &data);
        Ok(())
    }

    /// Return current escrow state.
    pub fn get_state(env: Env) -> Result<EscrowData, EscrowError> {
        state::load_escrow(&env)
    }
}
