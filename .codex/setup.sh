#!/usr/bin/env bash
set -euo pipefail

cd "$(git rev-parse --show-toplevel)"

echo "==> Codex local environment setup"

if ! command -v cargo >/dev/null 2>&1; then
  echo "cargo is required but was not found on PATH" >&2
  exit 1
fi

echo "==> Fetching Rust dependencies"
cargo fetch

echo "==> Building workspace"
cargo build --workspace

echo "==> Optional quality tools"
for tool in cargo-nextest cargo-audit cargo-deny cargo-semver-checks; do
  if command -v "$tool" >/dev/null 2>&1; then
    echo "present: $tool"
  else
    echo "missing: $tool (related action will explain how to install it)"
  fi
done

echo "==> Setup complete"
