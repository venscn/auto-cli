use auto_plugin_api::{PluginManifest, PluginRuntime};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RpcPluginRef {
    pub manifest: PluginManifest,
}

impl RpcPluginRef {
    pub fn trusted(manifest: PluginManifest) -> Option<Self> {
        (manifest.runtime == PluginRuntime::Rpc && manifest.has_rpc_trust_review())
            .then_some(Self { manifest })
    }
}
