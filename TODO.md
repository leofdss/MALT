# MALT roadmap

## 0.1.0 — Foundation

- [x] Start an isolated Toolbx environment with pinned Rust and a locked Cargo project.
- [x] Ship help, version and loopback health with liveness and vault readability as separate states.
- [x] Add static release builds, local installers and a guarded tag workflow. Verify x86-64, ARM64 and RISC-V 64 builds in Dev Distrobox.
- [ ] Publish an installable artifact after validating the live tag workflow and receiving release authorization.

## 0.2 — Import and practice

- [ ] Implement read-only Markdown/YAML import, path-derived IDs, ordered roadmaps, question and answer links, and deterministic progress.
- [ ] Submit answers through the service with create-only defaults, explicit revisions for updates, replay protection, preserved note structure and date rules.
- [ ] Accept when a fixture vault imports without changes, existing answers count correctly, broken links and invalid frontmatter have useful diagnostics, and retries or interrupted writes leave consistent data.

## 0.3 — Leitner and local study

- [ ] Add new and due queues, introduction, review and the shared calendar policy in [the study contract](docs/study-api.md).
- [ ] Preserve unknown YAML and Markdown bytes and provide a read-only migration preview.
- [ ] Accept when fixtures match existing Base order and intervals, including blank dates, missing plan dates, mastered and legacy levels, midnight boundaries, retries and revision conflicts.

## 0.4 — Optional language support

- [ ] Add independently configurable HTTP translation, feedback and card drafting using [the wire contract](docs/language-support.md) and a deterministic fake.
- [ ] Add card preview, explicit card selection and create with collision checks and the historical review fields.
- [ ] Accept when provider absence, malformed output and timeout leave ordinary study working and a committed practice answer survives. Draft-only calls cause zero vault writes.

## 0.5 — Terminal and MCP

- [ ] Add Ratatui client over loopback REST for roadmaps, progress, practice, card preview and confirmation, new and due queues, review and migration preview.
- [ ] Add local MCP with an explicit allowlist and schemas generated from the REST DTOs. Add examples, capability and failure tests for the terminal and agents.
- [ ] Accept when terminal study works with the editor closed, works without language support for basic study and clearly reports a stopped service. MCP and REST use the same study policies.

## 0.6 — Agent-assisted roadmap authoring

- [ ] Implement the learner interview, graph and budget validation, immutable idempotent preview, trusted exact lookup, and explicit human publication in [the authoring contract](docs/roadmap-authoring.md).
- [ ] Add the agent preview tool, trusted TUI approval and atomic create-only directory publication with a recoverable receipt.
- [ ] Accept when automated authorization, expiry, collision, concurrency, interruption and restart scenarios pass and real agent smoke sessions produce different paths for different learners.

## 1.0 — Stage 1 local release

- [ ] Try read-only import and compare progress and queues on a representative existing vault copy. Cut over to one writer for review fields. Provide an editor integration smoke and a rollback procedure.
- [ ] Stabilize v1 HTTP and MCP contracts with fixtures, written compatibility rules and a local end-to-end smoke from a clean checkout.
- [ ] Verify preflight diagnostics and clean setup. Add a guarded SemVer tag workflow with artifact verification and document release authorization.
- [ ] Accept when the terminal covers the complete local study journey, read and write contracts pass, real agent authoring passes, and downgrade and recovery steps are exercised.

## Stage 2 — Mobile delivery after the local release

- [ ] Create an original Flutter client for short guided lessons, progress, exercises and review against stable MALT REST DTOs.
- [ ] First test the journey with a private/local HTTPS ingress. Then deploy a single-user authenticated HTTPS gateway to loopback MALT. Enforce actor identity and resource ownership server-side, cover unauthorized access and replay, and keep MCP and the language-support adapter private.
- [ ] Accept when a real device finishes a lesson and review against staging, reconnect and retry preserve one mutation, expired sessions and forged client identity are denied, and the versioned contract tests pass. Decide future multi-user design separately.
