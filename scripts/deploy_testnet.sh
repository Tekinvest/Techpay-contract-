#!/bin/bash
set -e
echo "Building contracts..."
stellar contract build

echo "Deploying escrow to testnet..."
stellar contract deploy \
  --wasm target/wasm32-unknown-unknown/release/techpay_escrow.wasm \
  --source "$STELLAR_SECRET_KEY" \
  --network testnet

echo "Deploying timelock to testnet..."
stellar contract deploy \
  --wasm target/wasm32-unknown-unknown/release/techpay_timelock.wasm \
  --source "$STELLAR_SECRET_KEY" \
  --network testnet

echo "Done."
