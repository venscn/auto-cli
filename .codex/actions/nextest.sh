#!/usr/bin/env bash
set -euo pipefail

cd "$(git rev-parse --show-toplevel)"

if cargo nextest --version >/dev/null 2>&1; then
  cargo nextest run
else
  echo "cargo-nextest is not installed; falling back to cargo test --workspace" >&2
  echo "Install later with: cargo install cargo-nextest --locked" >&2
  cargo test --workspace
fi
