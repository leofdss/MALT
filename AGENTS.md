# MALT development

These rules apply to everyone working on MALT, including OpenCode. Read [README.md](README.md), [TODO.md](TODO.md) and the versioned designs under `docs/`. Keep requirements, decisions, fixtures and open questions in this repository.

## Principles

- Prioritize correctness, then simplicity, clear behavior, modularity and convenience.
- Keep the code readable for a Rust beginner. Add a module or interface when it hides real complexity or provides an I/O boundary. Prefer concrete types and small functions.
- Keep each rule in one place. Document public behavior with a short example and explain decisions that are hard to infer from the code.
- Make the default setup and checks repeatable from the terminal without AI, an external account or a live language provider.
- Preserve user notes. Validate before writes and design for retries, interruption and recovery.

## Rust and architecture

- Keep the binary entrypoint thin. Use feature modules with explicit APIs and private implementation details. Export only what callers use.
- Keep study policies in pure, synchronous code behind small concrete types. Pass dates and other environment inputs as values. Keep filesystem, HTTP and transport code at the edge.
- Use the Rust standard library for domain logic. Limit async to the HTTP and transport boundaries. If an advanced feature is needed elsewhere, keep it behind a small interface and explain why.
- For each new direct crate, record why it is needed, check its maintenance cost and license compatibility, and update `Cargo.lock` deliberately. Keep it behind a narrow boundary and out of public domain types.
- Prefer private fields for public domain types, validate them at construction and implement `Debug` where useful. Use distinct types when two IDs or units could be confused.
- Return expected errors as `Result` and diagnose them at the CLI or HTTP boundary. Reserve `unwrap` and `expect` for tests and proven local invariants. Write command data to stdout and diagnostics to stderr.
- REST and MCP share domain use cases and serializable DTOs. Preserve unknown note content and cover races, retries, revision conflicts and interrupted writes.

## Dev Distrobox

- Develop from the repository root in Bash. Run all agent setup and checks through Dev Distrobox, not directly on the host. Choose one backend per checkout and validate with both backends before handoff.
- Use Bash and run long commands in the foreground with a time limit and closed input. Keep interactive terminal sessions available for commands that intentionally open a shell.
- The setup uses Rust 1.96.1 and edition 2024, with Rust and its cache in the ignored `.dev/` directory. See [README.md](README.md) for prerequisites and container setup.

```bash
timeout 600 devdistrobox --backend toolbx -- ./scripts/postinstall.sh </dev/null
timeout 600 devdistrobox --backend distrobox -- ./scripts/postinstall.sh </dev/null
```

## Tests and validation

- Start each behavior change or bug fix with a small deterministic failing test. Use one clear scenario, fixed inputs and an explicit result, then implement the smallest correct change.
- Keep pure unit tests independent of the network, filesystem, real clock, randomness and sleeps. Use injected calendar dates and deterministic fakes. Use temporary vault fixtures for adapter and integration tests.
- Keep the default suite locked and offline. Run live provider, editor and device smokes separately.
- Keep `rust-toolchain.toml` and `Cargo.lock` in version control. Run each command below twice before handoff to confirm the same result in both backends.

```bash
timeout 600 devdistrobox --backend toolbx -- ./scripts/check.sh </dev/null
timeout 600 devdistrobox --backend distrobox -- ./scripts/check.sh </dev/null
```

## Documentation, commits and releases

- Put milestone tasks and acceptance in [TODO.md](TODO.md). Keep runnable examples in the README and versioned designs under `docs/`. Mark future behavior as planned until its acceptance checks pass.
- Use a topic branch and one logical English [Conventional Commit](https://www.conventionalcommits.org/) per authorized change. Commit, tag, push and publish only when authorized.
- Use SemVer from `main`. The release tag `vX.Y.Z` must match `Cargo.toml`. The tag workflow validates main ancestry, exact version and checks before publishing artifacts.

## Before handing off a change

- [ ] Domain decisions are testable without live services or external accounts.
- [ ] New dependencies have a reason and stay behind the appropriate boundary.
- [ ] Public behavior and planned behavior are distinguished in the documentation.
- [ ] The required checks pass in Toolbx and Distrobox, and the README and agent instructions agree with the project.
