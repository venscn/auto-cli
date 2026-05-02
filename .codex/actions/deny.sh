#!/usr/bin/env bash
set -euo pipefail

cd "$(git rev-parse --show-toplevel)"

if cargo deny --version >/dev/null 2>&1; then
  cargo deny check
else
  echo "cargo-deny is not installed." >&2
  echo "Install with: cargo install cargo-deny --locked" >&2
  exit 127
fi
