use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Capability {
    ReadWorkspace,
    WriteWorkspace,
    Network,
    SpawnProcess,
    ReadSecrets,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RuntimeKind {
    Wasm,
    Rpc,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PolicyDecision {
    pub allowed: bool,
    pub reason: String,
}

impl PolicyDecision {
    pub fn allow(reason: impl Into<String>) -> Self {
        Self {
            allowed: true,
            reason: reason.into(),
        }
    }

    pub fn deny(reason: impl Into<String>) -> Self {
        Self {
            allowed: false,
            reason: reason.into(),
        }
    }
}

pub fn evaluate(runtime: RuntimeKind, requested: &[Capability]) -> PolicyDecision {
    for capability in requested {
        match capability {
            Capability::SpawnProcess => {
                if runtime == RuntimeKind::Wasm {
                    return PolicyDecision::deny("wasm plugins cannot spawn processes");
                }
            }
            Capability::ReadSecrets => {
                return PolicyDecision::deny("secret access requires separate human review");
            }
            Capability::Network => {
                return PolicyDecision::deny("network access is disabled by default");
            }
            Capability::WriteWorkspace => {
                return PolicyDecision::deny(
                    "workspace write access requires separate human review",
                );
            }
            Capability::ReadWorkspace => {
                // Allowed by default in this policy version.
            }
        }
    }

    PolicyDecision::allow("capabilities fit the default policy")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wasm_plugins_cannot_spawn_processes() {
        let decision = evaluate(RuntimeKind::Wasm, &[Capability::SpawnProcess]);

        assert!(!decision.allowed);
    }

    #[test]
    fn network_is_not_allowed_by_default() {
        let decision = evaluate(RuntimeKind::Rpc, &[Capability::Network]);

        assert!(!decision.allowed);
    }

    #[test]
    fn write_workspace_is_not_allowed_by_default() {
        let decision = evaluate(RuntimeKind::Wasm, &[Capability::WriteWorkspace]);

        assert!(!decision.allowed);
    }
}
