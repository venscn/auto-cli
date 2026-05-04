use auto_policy::Capability;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PluginManifest {
    pub id: String,
    pub name: String,
    pub version: String,
    pub runtime: PluginRuntime,
    #[serde(default)]
    pub capabilities: Vec<Capability>,
    #[serde(default)]
    pub trust: PluginTrust,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum PluginRuntime {
    Wasm,
    Rpc,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PluginTrust {
    #[serde(default)]
    pub reviewed: bool,
    #[serde(default)]
    pub review_note: Option<String>,
}

impl PluginManifest {
    pub fn is_third_party_safe_default(&self) -> bool {
        self.runtime == PluginRuntime::Wasm
            && !self.capabilities.contains(&Capability::Network)
            && !self.capabilities.contains(&Capability::ReadSecrets)
            && !self.capabilities.contains(&Capability::SpawnProcess)
            && !self.capabilities.contains(&Capability::WriteWorkspace)
    }

    pub fn has_rpc_trust_review(&self) -> bool {
        self.runtime == PluginRuntime::Rpc
            && self.trust.reviewed
            && self
                .trust
                .review_note
                .as_deref()
                .is_some_and(|note| !note.trim().is_empty())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn safe_default_requires_wasm_without_privileged_capabilities() {
        let manifest = PluginManifest {
            id: "example".into(),
            name: "Example".into(),
            version: "0.1.0".into(),
            runtime: PluginRuntime::Wasm,
            capabilities: vec![Capability::ReadWorkspace],
            trust: PluginTrust::default(),
        };

        assert!(manifest.is_third_party_safe_default());
    }

    #[test]
    fn rpc_trust_requires_review_note() {
        let manifest = PluginManifest {
            id: "trusted-rpc".into(),
            name: "Trusted RPC".into(),
            version: "0.1.0".into(),
            runtime: PluginRuntime::Rpc,
            capabilities: Vec::new(),
            trust: PluginTrust {
                reviewed: true,
                review_note: Some("ADR-0002 approves subprocess isolation".into()),
            },
        };

        assert!(manifest.has_rpc_trust_review());
    }
}
