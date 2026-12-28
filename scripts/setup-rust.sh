#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/.."

export CARGO_HOME="$PWD/.dev/cargo"
export RUSTUP_HOME="$PWD/.dev/rustup"

if [[ ! -x "$CARGO_HOME/bin/rustup" ]]; then
    mkdir -p .dev
    curl --fail --silent --show-error --location https://sh.rustup.rs --output .dev/rustup-init.sh
    bash .dev/rustup-init.sh -y --no-modify-path --profile minimal --default-toolchain none
fi

"$CARGO_HOME/bin/cargo" --version
"$CARGO_HOME/bin/cargo" fetch --locked
