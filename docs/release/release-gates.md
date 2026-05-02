# Release Gates

Release, signing, policy, and plugin allowlist changes require an explicit review note.

## Required Local Gates
- `cargo fmt --check`
- `cargo clippy --workspace --all-targets --all-features -- -D warnings`
- `cargo test --workspace`
- `cargo test --doc`
- `scripts/smoke.sh`
- `scripts/eval.sh`

## Future Gates
- `cargo nextest run`
- `cargo audit`
- `cargo deny check`
- `cargo semver-checks`
- SBOM generation
- Artifact attestation
- Binary signing
