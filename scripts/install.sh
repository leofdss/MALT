#!/usr/bin/env bash

# Keep the installer in a function so Bash reads it in full before running it over a pipe.
install_malt() (
    set -euo pipefail

    if (( $# > 1 )); then
        printf 'Usage: install.sh [path-to-binary]\n' >&2
        exit 2
    fi

    bin_dir="$HOME/.local/bin"
    mkdir -p -- "$bin_dir"
    download="$(mktemp "$bin_dir/.malt.XXXXXXXX")"
    trap 'rm -f -- "$download"' EXIT

    if (( $# == 1 )); then
        cp -- "$1" "$download"
    else
        arch="$(uname -m)"
        if [[ "$(uname -s)" != Linux || ! "$arch" =~ ^(x86_64|aarch64|riscv64)$ ]]; then
            printf 'This installer supports Linux on x86_64, aarch64 and riscv64.\n' >&2
            exit 1
        fi

        curl --fail --silent --show-error --location \
            --output "$download" \
            "https://github.com/leofdss/MALT/releases/latest/download/malt-linux-$arch"
    fi

    chmod 755 "$download"
    "$download" --version
    mv -fT -- "$download" "$bin_dir/malt"
)

install_malt "$@"
