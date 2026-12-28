#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/.."

export CARGO_HOME="$PWD/.dev/cargo"
export RUSTUP_HOME="$PWD/.dev/rustup"
unset RUSTUP_TOOLCHAIN

if [[ -f /run/.toolboxenv || -e /run/.distrobox.rootless ]] ||
   [[ -n "${CONTAINER_ID:-}" && ( -f /run/.containerenv || -f /.dockerenv ) ]]; then
    . /etc/os-release
    if [[ "$ID" == ubuntu ]]; then
        packages=()
        for package in build-essential ca-certificates curl; do
            if [[ "$(dpkg-query -W -f='${Status}' "$package" 2>/dev/null)" != 'install ok installed' ]]; then
                packages+=("$package")
            fi
        done
        if (( ${#packages[@]} )); then
            sudo apt-get update
            sudo apt-get install -y --no-install-recommends "${packages[@]}"
        fi
    fi
fi

if ! command -v cc >/dev/null; then
    echo 'Rust setup can continue. To build and test, install a C toolchain with cc and system development libraries.' >&2
fi

if [[ ! -x "$CARGO_HOME/bin/rustup" ]]; then
    if ! command -v curl >/dev/null; then
        echo 'Install curl to download Rust.' >&2
        exit 1
    fi
    mkdir -p .dev
    installer=$(mktemp "$PWD/.dev/rustup-init.XXXXXXXX")
    trap 'rm -f -- "$installer"' EXIT
    curl --fail --silent --show-error --location https://sh.rustup.rs --output "$installer"
    bash "$installer" -y --no-modify-path --profile minimal --default-toolchain none
fi

# Run from the project root so rustup uses rust-toolchain.toml.
"$CARGO_HOME/bin/cargo" --version
"$CARGO_HOME/bin/cargo" fmt --version
"$CARGO_HOME/bin/cargo" clippy --version
"$CARGO_HOME/bin/cargo" fetch --locked
