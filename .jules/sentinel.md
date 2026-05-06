## 2025-05-14 - [Gap in Capability Enforcement]
**Vulnerability:** `WriteWorkspace` capability was defined in the domain but ignored by the policy engine, allowing it by default.
**Learning:** Simply defining a capability enum is not enough; every variant must be explicitly handled in the policy evaluator to prevent accidental "allow-by-default" behavior.
**Prevention:** Use exhaustive pattern matching or a default-deny approach for all capabilities in the `evaluate` function instead of checking for specific denials.

## 2026-05-06 - [Default-Deny via Exhaustive Matching]
**Vulnerability:** Capability policies using lists of `if` checks with `.contains()` are prone to "allow-by-default" errors when new capabilities are added but not explicitly denied.
**Learning:** Rust's exhaustive pattern matching on enums provides a compile-time guarantee that every security capability is explicitly handled (either allowed or denied).
**Prevention:** Always use `match` on capability enums in policy engines to ensure a strict default-deny posture for future variants.
