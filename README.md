# Techpay Contracts

Smart contract layer for **Techpay** — Programmable Payments Infrastructure for Africa, built on Stellar using [Soroban](https://soroban.stellar.org).

This repo contains all on-chain logic: escrow, conditional release, time-locked payments, and subscription enforcement.

---

## Table of Contents

1. [Overview](#overview)
2. [Architecture](#architecture)
3. [Folder Structure](#folder-structure)
4. [Contract Reference](#contract-reference)
5. [Getting Started](#getting-started)
6. [Testing](#testing)
7. [Deployment](#deployment)
8. [Security Model](#security-model)
9. [Contributing](#contributing)
10. [Roadmap](#roadmap)

---

## Overview

| Property | Value |
|---|---|
| Platform | Stellar / Soroban |
| Language | Rust |
| SDK | soroban-sdk 21.x |
| Network | Testnet + Mainnet |
| Build tool | stellar-cli |

**v1 scope:** Escrow, conditional release, time-lock. Subscription contract is in development.

---

## Architecture

```
┌─────────────────────────────────────────────────────────┐
│                  Techpay Contract Layer                  │
│                                                         │
│  ┌──────────────────┐   ┌──────────────────────────┐   │
│  │  Escrow Contract │   │ Conditional Release      │   │
│  │                  │   │ Contract                 │   │
│  │  lock_funds()    │   │                          │   │
│  │  release_funds() │   │  lock_funds()            │   │
│  │  refund_funds()  │   │  approve_condition()     │   │
│  │  get_state()     │   │  release_funds()         │   │
│  └──────────────────┘   │  refund_funds()          │   │
│                         └──────────────────────────┘   │
│  ┌──────────────────┐   ┌──────────────────────────┐   │
│  │ Timelock Contract│   │ Subscription Contract    │   │
│  │                  │   │ (in development)         │   │
│  │  lock_funds()    │   │                          │   │
│  │  claim()         │   │  create_plan()           │   │
│  │  get_state()     │   │  subscribe()             │   │
│  └──────────────────┘   │  charge()                │   │
│                         └──────────────────────────┘   │
│                                                         │
│  ┌─────────────────────────────────────────────────┐   │
│  │              shared/                             │   │
│  │  types.rs · errors.rs · events.rs               │   │
│  └─────────────────────────────────────────────────┘   │
└─────────────────────────────────────────────────────────┘
         │ invoked by
         ▼
┌─────────────────────────────────────────────────────────┐
│              Techpay Backend (stellar-cli / SDK)         │
│  Builds + signs + submits contract invocations          │
└─────────────────────────────────────────────────────────┘
```

### State Flow — Escrow

```
lock_funds()  →  PENDING
                    │
          ┌─────────┴──────────┐
    release_funds()       refund_funds()
          │                    │
       RELEASED            REFUNDED
```

---

## Folder Structure

```
Techpay-contract-/
│
├── contracts/
│   ├── escrow/
│   │   ├── src/
│   │   │   ├── lib.rs           # Contract entry — lockFunds, releaseFunds, refundFunds, getState
│   │   │   ├── state.rs         # Storage: save/load EscrowData from instance storage
│   │   │   ├── events.rs        # Emit: LOCKED, RELEASED, REFUNDED events
│   │   │   ├── errors.rs        # EscrowError enum (contracterror)
│   │   │   └── validation.rs    # Validate amount > 0, release_time > now
│   │   ├── tests/
│   │   │   └── test_escrow.rs   # Unit tests: lock, release, refund, early-release failure
│   │   └── Cargo.toml
│   │
│   ├── conditional_release/
│   │   ├── src/
│   │   │   ├── lib.rs           # Contract entry — multi-condition release logic
│   │   │   ├── conditions.rs    # Condition types: time, manual approval, multi-sig
│   │   │   ├── events.rs        # Emit: CONDITION_MET, RELEASED events
│   │   │   └── errors.rs        # ConditionalError enum
│   │   ├── tests/
│   │   │   └── test_conditional.rs
│   │   └── Cargo.toml
│   │
│   ├── timelock/
│   │   ├── src/
│   │   │   ├── lib.rs           # Contract entry — lock until timestamp, then claim
│   │   │   ├── state.rs         # TimelockData storage
│   │   │   ├── events.rs        # Emit: LOCKED, CLAIMED events
│   │   │   └── errors.rs        # TimelockError enum
│   │   ├── tests/
│   │   │   └── test_timelock.rs
│   │   └── Cargo.toml
│   │
│   └── subscription/            # In development
│       ├── src/
│       │   ├── lib.rs           # create_plan, subscribe, charge, cancel
│       │   ├── state.rs         # Plan + Subscription storage
│       │   └── events.rs        # SUBSCRIBED, CHARGED, CANCELLED events
│       ├── tests/
│       │   └── test_subscription.rs
│       └── Cargo.toml
│
├── shared/
│   ├── src/
│   │   ├── lib.rs               # Re-exports
│   │   ├── types.rs             # PaymentStatus, Party — shared across contracts
│   │   ├── errors.rs            # TechpayError — shared error codes
│   │   └── events.rs            # Shared event helpers
│   └── Cargo.toml
│
├── scripts/
│   ├── deploy_testnet.sh        # Build + deploy all contracts to testnet
│   ├── deploy_mainnet.sh        # Build + deploy to mainnet (requires confirmation)
│   ├── invoke_escrow.sh         # Example: invoke lock_funds on deployed contract
│   └── run_tests.sh             # Run full test suite
│
├── docs/                        # Extended documentation
│
├── .github/
│   ├── workflows/
│   │   └── ci.yml               # Lint → fmt → test → build on every PR
│   └── ISSUE_TEMPLATE/
│       ├── bug_report.md
│       └── feature_request.md
│
├── Cargo.toml                   # Workspace root
├── Cargo.lock
├── Makefile                     # Developer shortcuts
├── .gitignore
└── README.md
```

---

## Contract Reference

### Escrow Contract (`contracts/escrow`)

Trustless two-party escrow. Payer locks funds; receiver claims after release time; payer can refund before release time.

| Function | Caller | Description |
|---|---|---|
| `lock_funds(payer, receiver, token, amount, release_time)` | Payer | Lock tokens into contract |
| `release_funds(caller)` | Receiver | Release to receiver after release_time |
| `refund_funds(caller)` | Payer | Refund to payer before release_time |
| `get_state()` | Anyone | Return current EscrowData |

**Events:** `LOCKED`, `RELEASED`, `REFUNDED`

**Errors:** `NotInitialized`, `AlreadySettled`, `TooEarly`, `Unauthorized`, `InvalidAmount`, `InvalidReleaseTime`

---

### Conditional Release Contract (`contracts/conditional_release`)

Extends escrow with explicit condition approval. Funds release only when all conditions are marked met.

| Function | Description |
|---|---|
| `lock_funds(...)` | Lock with list of required conditions |
| `approve_condition(condition_id)` | Mark a condition as met (authorized approver only) |
| `release_funds()` | Release when all conditions met |
| `refund_funds()` | Refund if conditions not met within deadline |

---

### Timelock Contract (`contracts/timelock`)

Simple time-locked payment. Receiver can claim only after the unlock timestamp.

| Function | Description |
|---|---|
| `lock_funds(receiver, token, amount, unlock_time)` | Lock until timestamp |
| `claim(caller)` | Receiver claims after unlock_time |
| `get_state()` | Return TimelockData |

---

### Subscription Contract (`contracts/subscription`) — In Development

On-chain subscription plan management. Backend triggers `charge()` on billing cycle.

| Function | Description |
|---|---|
| `create_plan(merchant, token, amount, interval)` | Merchant creates a plan |
| `subscribe(subscriber, plan_id)` | User subscribes |
| `charge(plan_id, subscriber)` | Backend triggers payment |
| `cancel(subscriber, plan_id)` | Cancel subscription |

---

## Getting Started

### Prerequisites

```bash
# Install Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
rustup target add wasm32-unknown-unknown

# Install Stellar CLI
cargo install --locked stellar-cli --features opt

# Configure testnet identity
stellar keys generate --global techpay-dev --network testnet
stellar keys fund techpay-dev --network testnet
```

### Build

```bash
make build
# or
stellar contract build
```

### Test

```bash
make test
# or
cargo test --workspace
```

---

## Testing

Each contract has a dedicated test file using the Soroban test harness:

```
contracts/escrow/tests/test_escrow.rs          # lock, release, refund, early-release failure
contracts/conditional_release/tests/           # condition approval, partial conditions
contracts/timelock/tests/                      # claim before/after unlock time
contracts/subscription/tests/                  # plan creation, subscribe, charge, cancel
```

Run all tests:
```bash
cargo test --workspace
```

---

## Deployment

```bash
# Testnet
export STELLAR_SECRET_KEY=S...
make deploy-testnet

# Mainnet (review script first)
bash scripts/deploy_mainnet.sh
```

After deployment, save the contract IDs to your backend `.env`:
```
ESCROW_CONTRACT_ID=C...
TIMELOCK_CONTRACT_ID=C...
CONDITIONAL_CONTRACT_ID=C...
```

---

## Security Model

- **No admin key:** Contracts have no privileged admin. All actions require the relevant party's signature.
- **Re-entrancy:** Soroban's execution model prevents re-entrancy by design.
- **Replay protection:** Stellar sequence numbers prevent transaction replay.
- **Input validation:** All amounts and timestamps validated before state changes.
- **Minimal state:** Contracts store only what is necessary. No off-chain data dependencies.
- **Audit-ready:** Each contract is a single-purpose module with clear error codes and events.

---

## Contributing

1. Pick an issue from the [issue tracker](https://github.com/Tekinvest/Techpay-contract-/issues)
2. Branch: `git checkout -b feat/your-feature`
3. Code + tests (`cargo test --workspace`)
4. `make lint && make fmt`
5. Open a PR against `main`

---

## Roadmap

- [ ] Subscription contract — full implementation
- [ ] Multi-sig condition approval
- [ ] Milestone-based payout (N conditions → N partial releases)
- [ ] Backend SDK for contract invocation
- [ ] Formal security audit

---

## License

MIT
