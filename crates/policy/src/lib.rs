use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Capability {
    ReadWorkspace,
    WriteWorkspace,
    Network,
    SpawnProcess,
    ReadSecrets,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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
    // Single pass to check all policy rules for efficiency while maintaining priority
    let mut denied_wasm_process = false;
    let mut denied_secrets = false;
    let mut denied_network = false;

    for cap in requested {
        match cap {
            Capability::SpawnProcess if runtime == RuntimeKind::Wasm => denied_wasm_process = true,
            Capability::ReadSecrets => denied_secrets = true,
            Capability::Network => denied_network = true,
            _ => {}
        }
    }

    if denied_wasm_process {
        return PolicyDecision::deny("wasm plugins cannot spawn processes");
    }
    if denied_secrets {
        return PolicyDecision::deny("secret access requires separate human review");
    }
    if denied_network {
        return PolicyDecision::deny("network access is disabled by default");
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
}
