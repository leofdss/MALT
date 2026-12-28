# MALT

MALT Aids Language Training is a local Rust service for studying languages from Markdown notes. Version 0.1.0 starts the service and reports its liveness and vault directory readability.

## Name

**MALT** is a recursive acronym for **MALT Aids Language Training**. The name describes the service's purpose: helping people study languages with local Markdown notes.

## First launch

Run from the repository root in Bash. The first setup needs network access. It installs Rust using the version pinned in `rust-toolchain.toml`, including rustfmt and Clippy, and fetches the locked dependencies. Rust and its cache live in the ignored `.dev/` directory.

On Linux, install Bash, curl, and a C toolchain with `cc` and system development libraries. Then run:

```bash
timeout 600 ./scripts/postinstall.sh </dev/null
```

[Dev Distrobox](https://github.com/leofdss/dev-distrobox) is an optional runner for per-project containers. Both manifests use Ubuntu 26.04. Install Dev Distrobox, rootless Podman, and the backend you plan to use. Use `toolbox.conf` with Toolbx or `distrobox.ini` with [Distrobox](https://distrobox.it/). The setup installs missing build packages inside the container.

Choose one backend per checkout. The two manifests use the same container name for a checkout named `MALT`.

```bash
timeout 600 devdistrobox --backend toolbx -- ./scripts/postinstall.sh </dev/null
# Or use Distrobox.
timeout 600 devdistrobox --backend distrobox -- ./scripts/postinstall.sh </dev/null
```

To use Distrobox directly, run:

```bash
timeout 600 distrobox assemble create --file distrobox.ini </dev/null
timeout 600 distrobox enter MALT -- ./scripts/postinstall.sh </dev/null
```

The following commands run on the host. To run them in a container, use the same backend prefix you used for setup.

```bash
timeout 600 ./scripts/cargo.sh run --locked --offline -- serve </dev/null
```

In a second Bash terminal, query the default local address.

```bash
curl --fail --include http://127.0.0.1:8732/v1/health
```

The response has HTTP 200 and `X-Api-Version: v1`. Its body is `{"status":"ok","vault":"unconfigured"}` with the launch command above. To probe a directory, append `--vault /absolute/path/to/notes` after `serve`. The vault value is `readable` when the directory can be opened or `unavailable` when it cannot. This is a read-only probe. All three vault states allow a live server to return HTTP 200. `serve --bind` accepts a loopback IP and port, including IPv6 loopback.

```bash
./scripts/cargo.sh run --offline --locked -- --help
./scripts/cargo.sh run --offline --locked -- --version
timeout 600 ./scripts/check.sh </dev/null
timeout 600 ./scripts/check.sh </dev/null
```

[TODO.md](TODO.md) is the development roadmap. [The study contract](docs/study-api.md) and [the authoring contract](docs/roadmap-authoring.md) describe planned features.

## Build and install

Build a static binary for the current architecture in the selected Dev Distrobox environment. The Toolbx command is shown; use `--backend distrobox` for a Distrobox build.

```bash
timeout 600 devdistrobox --backend toolbx -- ./scripts/release.sh </dev/null
```

The script writes `dist/malt-linux-$(uname -m)`. Pass `x86_64`, `aarch64` or `riscv64` to select targets. Cross builds require the matching GNU C cross-compiler, libc development files and Rust target standard library.

Install a local artifact into `~/.local/bin` on the host:

```bash
./scripts/install.sh "./dist/malt-linux-$(uname -m)"
```

Once a stable GitHub release is published, the installer can download its latest stable binary:

```bash
curl -fsSL https://raw.githubusercontent.com/leofdss/MALT/main/scripts/install.sh | bash
```

## Release

Push a `vX.Y.Z` tag on a commit reachable from `main`, with a version matching `Cargo.toml`. The [Release workflow](.github/workflows/release.yml) rejects invalid tags and commits outside `main`, runs the locked checks and publishes static x86-64, ARM64 and RISC-V 64 binaries to GitHub Releases. An `-rc.N` suffix creates a pre-release. Create and push release tags only with release authorization.

## License

Licensed under the GNU General Public License, version 3 (`GPL-3.0-only`). See [COPYING.md](COPYING.md).
