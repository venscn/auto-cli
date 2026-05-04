## 2025-05-22 - Environment-Specific Toolchain Constraints
**Learning:** The sandbox environment might have a lower Rust version (1.94.0) than what's specified in `Cargo.toml` (1.95). Modifying `Cargo.toml` to match the environment is a violation of project constraints.
**Action:** Always verify if a build configuration change is allowed before applying it. If an environment mismatch occurs, handle it locally for testing but revert before submission.

## 2025-05-22 - Single-Pass Collection Iteration
**Learning:** Using `fold` to calculate multiple metrics (e.g., `total` and `max`) in a single pass is a common O(n) optimization that avoids redundant iterations over the same collection.
**Action:** Look for multiple `.iter()...` calls on the same collection that can be combined into a single `fold` or `for` loop.
