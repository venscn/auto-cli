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

pub fn evaluate_one(runtime: RuntimeKind, capability: &Capability) -> PolicyDecision {
    match (runtime, capability) {
        (RuntimeKind::Wasm, Capability::SpawnProcess) => {
            PolicyDecision::deny("wasm plugins cannot spawn processes")
        }
        (_, Capability::ReadSecrets) => {
            PolicyDecision::deny("secret access requires separate human review")
        }
        (_, Capability::Network) => PolicyDecision::deny("network access is disabled by default"),
        (_, Capability::WriteWorkspace) => {
            PolicyDecision::deny("workspace write access requires separate human review")
        }
        (_, Capability::ReadWorkspace) => {
            PolicyDecision::allow("read access to workspace is permitted")
        }
        (RuntimeKind::Rpc, Capability::SpawnProcess) => {
            PolicyDecision::allow("rpc plugins may spawn processes")
        }
    }
}

pub fn evaluate(runtime: RuntimeKind, requested: &[Capability]) -> PolicyDecision {
    for capability in requested {
        let decision = evaluate_one(runtime.clone(), capability);
        if !decision.allowed {
            return decision;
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

    #[test]
    fn read_workspace_is_allowed() {
        let decision = evaluate(RuntimeKind::Wasm, &[Capability::ReadWorkspace]);
        assert!(decision.allowed);
    }
}
