use anyhow::{Context, Result, bail};
use auto_plugin_api::{PluginManifest, PluginRuntime};
use auto_policy::{RuntimeKind, evaluate};
use std::{fs, path::Path};

pub fn load_manifest(path: &Path) -> Result<PluginManifest> {
    let raw = fs::read_to_string(path)
        .with_context(|| format!("failed to read plugin manifest {}", path.display()))?;
    let manifest: PluginManifest = toml::from_str(&raw)
        .with_context(|| format!("failed to parse plugin manifest {}", path.display()))?;
    validate_manifest(&manifest)?;
    Ok(manifest)
}

pub fn validate_manifest(manifest: &PluginManifest) -> Result<()> {
    if manifest.runtime == PluginRuntime::Rpc && !manifest.has_rpc_trust_review() {
        bail!(
            "plugin {} denied: rpc plugins require a trust review note",
            manifest.id
        );
    }

    let runtime = match manifest.runtime {
        PluginRuntime::Wasm => RuntimeKind::Wasm,
        PluginRuntime::Rpc => RuntimeKind::Rpc,
    };
    let decision = evaluate(runtime, &manifest.capabilities);

    if decision.allowed {
        Ok(())
    } else {
        bail!("plugin {} denied: {}", manifest.id, decision.reason)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use auto_policy::Capability;

    #[test]
    fn rejects_network_capability() {
        let manifest = PluginManifest {
            id: "net".into(),
            name: "Network".into(),
            version: "0.1.0".into(),
            runtime: PluginRuntime::Wasm,
            capabilities: vec![Capability::Network],
            trust: auto_plugin_api::PluginTrust::default(),
        };

        assert!(validate_manifest(&manifest).is_err());
    }

    #[test]
    fn rejects_unreviewed_rpc_manifest() {
        let manifest = PluginManifest {
            id: "rpc".into(),
            name: "RPC".into(),
            version: "0.1.0".into(),
            runtime: PluginRuntime::Rpc,
            capabilities: Vec::new(),
            trust: auto_plugin_api::PluginTrust::default(),
        };

        assert!(validate_manifest(&manifest).is_err());
    }
}
