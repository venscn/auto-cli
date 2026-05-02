#!/usr/bin/env bash
set -euo pipefail

cd "$(git rev-parse --show-toplevel)"

if cargo metadata --no-deps --format-version 1 | grep -q '"bench"'; then
  cargo bench --workspace
else
  echo "No Cargo bench targets are defined yet."
fi
