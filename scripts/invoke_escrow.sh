#!/bin/bash
# Example: invoke lock_funds on deployed escrow contract
stellar contract invoke \
  --id "$ESCROW_CONTRACT_ID" \
  --source "$STELLAR_SECRET_KEY" \
  --network testnet \
  -- lock_funds \
  --payer "$PAYER_ADDRESS" \
  --receiver "$RECEIVER_ADDRESS" \
  --token "$TOKEN_ADDRESS" \
  --amount 1000000 \
  --release_time "$RELEASE_TIMESTAMP"
