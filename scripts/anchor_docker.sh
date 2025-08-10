#!/usr/bin/env bash
set -euo pipefail

# Colors
GREEN='\033[0;32m'
NC='\033[0m'

echo -e "${GREEN}==> Environment versions${NC}"
solana --version || true
anchor --version || true
rustc --version || true
cargo --version || true

# Ensure keypair exists
mkdir -p /root/.config/solana
if [ ! -f /root/.config/solana/id.json ]; then
  echo -e "${GREEN}==> Generating Solana keypair for tests${NC}"
  solana-keygen new --no-bip39-passphrase -f -o /root/.config/solana/id.json >/dev/null
fi

# Configure local cluster
solana config set --url http://localhost:8899 --keypair /root/.config/solana/id.json >/dev/null

# Move to anchor workspace
cd /work/rust/anchor

# Optional: print dependency tree for debugging
# cargo metadata --format-version=1 | jq '.packages[] | {name, version}'

# Build once
echo -e "\n${GREEN}==> anchor build${NC}"
anchor build

# Run tests for each program with --skip-build to avoid rebuilding
echo -e "\n${GREEN}==> anchor test -p relayer_verifier --skip-build${NC}"
anchor test -p relayer_verifier --skip-build

echo -e "\n${GREEN}==> anchor test -p whitelist_hook --skip-build${NC}"
anchor test -p whitelist_hook --skip-build

echo -e "\n${GREEN}==> All tests completed${NC}"
