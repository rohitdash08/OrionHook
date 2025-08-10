#!/usr/bin/env bash
set -euo pipefail

REPO_ROOT=$(cd "$(dirname "$0")/.." && pwd)
cd "$REPO_ROOT/anchor"

RELAYER_ID=$(anchor keys list | awk '/relayer_verifier/ {print $2}')
HOOK_ID=$(anchor keys list | awk '/whitelist_hook/ {print $2}')

solana-test-validator --reset --limit-ledger-size 500000000 \
  --bpf-program "$RELAYER_ID" target/deploy/relayer_verifier.so \
  --bpf-program "$HOOK_ID" target/deploy/whitelist_hook.so
