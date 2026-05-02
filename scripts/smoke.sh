#!/usr/bin/env bash
set -euo pipefail

import_output="$(mktemp)"
trap 'rm -f "$import_output"' EXIT

cargo run -q -p auto-cli -- import . >"$import_output"
cargo run -q -p auto-cli -- policy explain wasm --capability read-workspace
cargo run -q -p auto-cli -- policy explain wasm --capability network
cargo run -q -p auto-cli -- plugin list
cargo run -q -p auto-cli -- eval
