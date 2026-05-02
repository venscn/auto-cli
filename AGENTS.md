# Product Contract

## Goal
Build a production-grade, top-tier CLI with low coupling, clear modular architecture, high security, import and upgrade workflows, eval-driven evolution, and a general-purpose plugin system.

## Hard Constraints
- Language: Rust workspace.
- Third-party plugins: Wasm by default.
- Trusted heavy plugins: subprocess RPC only.
- In-process native plugins are out of scope.
- Do not add unrestricted network access by default.
- Do not modify release, signing, policy, or plugin allowlist files without a separate review note.
- Prefer deletion, reuse, and small reversible diffs.

## Architecture Boundaries
- `crates/domain`: pure domain types and rules; no filesystem, process, network, or terminal IO.
- `crates/app`: use-case orchestration; depends on interfaces and stable domain types.
- `crates/cli`: argument parsing, terminal output, exit behavior.
- `crates/policy`: capability decisions and permission checks.
- `crates/plugin-api`: stable manifest/schema surface for plugins.
- `crates/plugin-host`: plugin discovery, validation, and lifecycle coordination.
- `crates/plugin-wasm`: Wasm adapter boundary.
- `crates/plugin-rpc`: subprocess RPC adapter boundary.
- `crates/importers`: project inspection and import planning.
- `crates/evolution`: eval-loop orchestration primitives.

## Required Checks
- `cargo fmt --check`
- `cargo clippy --workspace --all-targets --all-features -- -D warnings`
- `cargo test --workspace`
- `cargo test --doc`
- `scripts/smoke.sh`
- `scripts/eval.sh`

## Done Means
- Code is implemented and formatted.
- Tests cover changed behavior.
- Docs explain architecture or user-visible behavior changes.
- Release impact and plugin/API compatibility are noted when relevant.
- Verification output has been read before claiming success.
