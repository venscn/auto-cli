## 2025-05-22 - [Implicit Capability Allow]
**Vulnerability:** Plugins could obtain `WriteWorkspace` capability by default because it was not explicitly checked in the default-deny policy.
**Learning:** In a capability-based system, a "default-deny" policy must explicitly enumerate and reject all privileged capabilities. Missing one variant in the match/if-chain leads to implicit allow.
**Prevention:** Use exhaustive matching on Capability enums where possible, or ensure the final fallback is a strict deny if the capability list is not empty.
