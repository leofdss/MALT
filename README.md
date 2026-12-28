# MALT

MALT Aids Language Training is a local Rust service for studying languages from Markdown notes. Version 0.1.0 starts the service and reports its liveness and vault directory readability.

## First launch

Install Podman, Toolbx and the `devdistrobox` command on the host. Run these commands from the repository root in Bash. The image build and Rust setup require network access.

```bash
timeout 600 podman build -t localhost/malt-toolbox:26.04 -f Containerfile . </dev/null
timeout 600 devdistrobox -- ./scripts/setup-rust.sh </dev/null
timeout 600 devdistrobox -- ./scripts/rust.sh cargo run --offline --locked -- serve </dev/null
```

In a second Bash terminal, query the default local address.

```bash
curl --fail --include http://127.0.0.1:8732/v1/health
```

The response has HTTP 200 and `X-Api-Version: v1`. Its body is `{"status":"ok","vault":"unconfigured"}` with the launch command above. To probe a directory, append `--vault /absolute/path/to/notes` after `serve`. The vault value is `readable` when the directory can be opened or `unavailable` when it cannot. This is a read-only probe. All three vault states allow a live server to return HTTP 200. `serve --bind` accepts a loopback IP and port, including IPv6 loopback.

```bash
devdistrobox -- ./scripts/rust.sh cargo run --offline --locked -- --help
devdistrobox -- ./scripts/rust.sh cargo run --offline --locked -- --version
timeout 600 devdistrobox -- ./scripts/rust.sh ./scripts/check.sh </dev/null
```

[TODO.md](TODO.md) is the development roadmap. [The study contract](docs/study-api.md) and [the authoring contract](docs/roadmap-authoring.md) describe planned features.
