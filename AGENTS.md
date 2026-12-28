# MALT development

Develop in the MALT Toolbx container. Use Bash and run long commands in the foreground with a time limit and closed input. Follow the first launch and setup commands in [README.md](README.md). The setup puts Rust and its cache in the ignored .dev directory. Use Rust 1.96.1 and edition 2024. Keep Cargo.lock in version control and run the normal checks offline. Update the lockfile deliberately when changing dependencies.

Start changed behavior with a deterministic failing test. Run it, implement the smallest correct change, then run the full format, Clippy and test script twice in Toolbx. Use temporary fixtures, injected calendar dates and deterministic adapter fakes. Keep live tool and device smokes separate from the offline suite.

Keep the binary entrypoint thin. Use feature modules with explicit module APIs. Put pure study policies behind small concrete types and keep filesystem, HTTP and transport code at the edge. REST and MCP share domain use cases and serializable DTOs. Diagnose failure at the boundary. Validate input before writes and cover races, retries and interruption when touching vault data. Evaluate direct dependencies by correctness and maintenance cost.

Keep requirements, decisions, fixtures and open questions in this repository. Put milestone tasks and acceptance in [TODO.md](TODO.md). Keep runnable examples in the README and versioned designs under docs. Mark future behavior as planned until its acceptance checks pass.

Use a topic branch and one logical English Conventional Commit per authorized change. Use SemVer from main. The release tag vX.Y.Z must match the Cargo manifest. The planned tag workflow validates main ancestry, exact version and checks before publishing artifacts. Commit, tag, push and publish only when authorized.
