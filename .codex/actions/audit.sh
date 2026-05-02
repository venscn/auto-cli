#!/usr/bin/env bash
set -euo pipefail

cd "$(git rev-parse --show-toplevel)"

if cargo audit --version >/dev/null 2>&1; then
  cargo audit
else
  echo "cargo-audit is not installed." >&2
  echo "Install with: cargo install cargo-audit --locked" >&2
  exit 127
fi
