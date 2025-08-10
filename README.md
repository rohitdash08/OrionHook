# Token-2022 Transfer Hook AMM Project

This repository contains a production-grade scaffold for building and testing Token-2022 Transfer Hook integrations on Solana using Anchor.

- On-chain programs (Anchor): `anchor/`
- Frontend app (Next.js, separable): `app/`
- Dockerized build/test environment: `docker-compose.yml`, `Makefile`
- Scripts: `scripts/`

## Quick Start (Docker)

```bash
# From repository root
docker pull ghcr.io/coral-xyz/anchor:0.30.1
make test
```

- `make test` builds programs and runs tests for:
  - `relayer_verifier`
  - `whitelist_hook`

## Project Structure

```
.
├─ app/                         # Frontend (Next.js) - isolated from Rust/Anchor
│  └─ README.md                 # Frontend instructions
├─ anchor/                      # Anchor workspace (programs, tests, IDLs)
│  ├─ programs/
│  │  ├─ relayer_verifier/
│  │  └─ whitelist_hook/
│  ├─ Anchor.toml
│  └─ Cargo.toml (workspace)
├─ scripts/
│  └─ anchor_docker.sh          # Container entrypoint for build/test
├─ .github/
│  └─ workflows/
│     └─ ci.yml                 # CI: build + tests via Docker
├─ docker-compose.yml
├─ Makefile
└─ README.md
```

## Coding Standards

- Rust formatting: `rustfmt` (use `cargo fmt` inside container)
- Lints: prefer `clippy` (`cargo clippy --all-targets -- -D warnings`)
- Anchor imports: prefer `anchor_lang::solana_program` re-export
- No direct `solana-program` dependency in manifests to avoid version drift

## Environments

- Local (Docker): `ghcr.io/coral-xyz/anchor:0.30.1`
- Local validator: managed by `anchor test`

## Roadmap

See `plan.md` for the implementation plan and progress tracking.
