## 2025-03-04 - [Policy Evaluation & CLI streaming]
**Learning:** Avoid breaking changes even for "obvious" optimizations like changing `String` to `Cow<'static, str>` in public structs. Prefer single-pass validation in policy engines to avoid O(K*N) overhead. streaming JSON to stdout is better than buffering in memory. Deferring telemetry initialization avoids overhead for help/version flags.
**Action:** Always check public API surface before changing types. Use `serde_json::to_writer` for large outputs. Defer global init until after CLI parsing.
