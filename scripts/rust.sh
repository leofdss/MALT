#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/.."

export CARGO_HOME="$PWD/.dev/cargo"
export RUSTUP_HOME="$PWD/.dev/rustup"
export PATH="$CARGO_HOME/bin:$PATH"
unset RUSTUP_TOOLCHAIN
exec "$@"
