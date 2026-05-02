# Plugin Capability Model

## Runtime Policy
Third-party plugins use Wasm by default. Trusted heavy plugins may use subprocess RPC when a review explains why Wasm is insufficient.

In-process native plugins are intentionally unsupported.

## Default Capability Decisions
- `read-workspace`: allowed when scoped by manifest and path rules.
- `write-workspace`: review-sensitive.
- `network`: denied by default.
- `spawn-process`: denied for Wasm plugins.
- `read-secrets`: denied without separate human review.

## Manifest Sketch

```toml
id = "example"
name = "Example"
version = "0.1.0"
runtime = "wasm"
capabilities = ["read-workspace"]
```

Trusted RPC plugins must carry review metadata and are rejected without it:

```toml
id = "trusted-heavy-plugin"
name = "Trusted Heavy Plugin"
version = "0.1.0"
runtime = "rpc"
capabilities = ["read-workspace"]

[trust]
reviewed = true
review_note = "ADR-0002 approves subprocess RPC isolation for this plugin."
```
