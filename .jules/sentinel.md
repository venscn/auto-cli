## 2025-05-14 - [Gap in Capability Enforcement]
**Vulnerability:** `WriteWorkspace` capability was defined in the domain but ignored by the policy engine, allowing it by default.
**Learning:** Simply defining a capability enum is not enough; every variant must be explicitly handled in the policy evaluator to prevent accidental "allow-by-default" behavior.
**Prevention:** Use exhaustive pattern matching or a default-deny approach for all capabilities in the `evaluate` function instead of checking for specific denials.
