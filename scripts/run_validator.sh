#!/usr/bin/env bash
set -euo pipefail

# Start a local Solana test validator with a clean ledger in ./test-ledger
mkdir -p test-ledger
solana-test-validator \
  --ledger ./test-ledger \
  --reset \
  --limit-ledger-size \
  --rpc-port 8899 \
  --faucet-port 9900 \
  --slots-per-epoch 64 \
  --quiet
