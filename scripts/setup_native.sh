#!/usr/bin/env bash
set -euo pipefail

# This script installs Solana 1.17.x and Anchor CLI 0.30.1 for native (non-Docker) workflow.
# It does NOT change your Rust versions beyond installing anchor-cli via cargo.

if ! command -v solana >/dev/null 2>&1; then
  echo "Installing Solana 1.17.28..."
  sh -c "$(curl -sSfL https://release.solana.com/v1.17.28/install)"
  export PATH="$HOME/.local/share/solana/install/active_release/bin:$PATH"
fi

# Persist PATH for current shell users
if ! grep -q 'solana/install/active_release/bin' "$HOME/.bashrc" 2>/dev/null; then
  echo 'export PATH="$HOME/.local/share/solana/install/active_release/bin:$PATH"' >> "$HOME/.bashrc"
fi

# Install Anchor CLI 0.30.1 (matches rust/anchor/Cargo.toml workspace)
if ! command -v anchor >/dev/null 2>&1; then
  echo "Installing Anchor CLI 0.30.1..."
  cargo install --locked --version 0.30.1 anchor-cli
fi

# Configure Solana to localnet and ensure keypair exists
mkdir -p "$HOME/.config/solana"
if [ ! -f "$HOME/.config/solana/id.json" ]; then
  solana-keygen new --no-bip39-passphrase -f -o "$HOME/.config/solana/id.json"
fi
solana config set --url http://localhost:8899 --keypair "$HOME/.config/solana/id.json"

solana --version
anchor --version
