#!/usr/bin/env bash
set -euo pipefail

SOLANA_URL=${SOLANA_URL:-https://api.devnet.solana.com}
export ANCHOR_PROVIDER_URL=$SOLANA_URL
export ANCHOR_WALLET=${ANCHOR_WALLET:-$HOME/.config/solana/id.json}

anchor build
anchor deploy --provider.cluster devnet

echo "Deployed relayer_verifier to devnet. Update Anchor.toml with the new program ID."
