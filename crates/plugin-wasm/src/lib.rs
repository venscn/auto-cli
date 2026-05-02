use auto_plugin_api::{PluginManifest, PluginRuntime};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WasmPluginRef {
    pub manifest: PluginManifest,
}

impl WasmPluginRef {
    pub fn new(manifest: PluginManifest) -> Option<Self> {
        (manifest.runtime == PluginRuntime::Wasm).then_some(Self { manifest })
    }
}
