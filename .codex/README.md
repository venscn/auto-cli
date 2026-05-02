# Codex Local Environment

This directory contains the project-local Codex app worktree setup and action scripts.

Official Codex app local environments store shared project configuration under the project root `.codex` directory. Setup scripts run when Codex creates a new worktree, and actions appear in the app top bar for quick terminal execution.

## Setup Script

Use `.codex/setup.sh` as the local environment setup script.

It performs a conservative Rust workspace bootstrap:
- verifies `cargo` is available;
- fetches dependencies;
- builds the workspace;
- reports optional quality tools that can be installed for richer actions.

## Actions

Add these scripts as Codex app actions:

| Name | Script | Purpose |
| --- | --- | --- |
| Eval | `.codex/actions/eval.sh` | Run the repository quality gate. |
| Test | `.codex/actions/test.sh` | Run workspace tests. |
| Nextest | `.codex/actions/nextest.sh` | Prefer `cargo nextest run`, fallback to `cargo test --workspace`. |
| Audit | `.codex/actions/audit.sh` | Run `cargo audit` when installed. |
| Deny | `.codex/actions/deny.sh` | Run `cargo deny check` when installed. |
| Bench | `.codex/actions/bench.sh` | Run benchmarks when present. |
| Smoke | `.codex/actions/smoke.sh` | Exercise the CLI smoke path. |

## Portable Manifest

`.codex/local-environment.toml` documents the intended setup/action mapping in a reviewable format. If the Codex app regenerates its own local environment file, keep these scripts as the stable command targets.
