#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/.."

./scripts/cargo.sh fmt --all -- --check
./scripts/cargo.sh clippy --offline --locked --all-targets --all-features -- -D warnings
./scripts/cargo.sh test --offline --locked --all-features
