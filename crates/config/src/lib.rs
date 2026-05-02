use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::{fs, path::Path};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AutoConfig {
    #[serde(default = "default_color")]
    pub color: String,
    #[serde(default)]
    pub allow_network: bool,
}

impl Default for AutoConfig {
    fn default() -> Self {
        Self {
            color: default_color(),
            allow_network: false,
        }
    }
}

pub fn load_config(path: &Path) -> Result<AutoConfig> {
    if !path.exists() {
        return Ok(AutoConfig::default());
    }

    let raw = fs::read_to_string(path)
        .with_context(|| format!("failed to read config {}", path.display()))?;
    toml::from_str(&raw).with_context(|| format!("failed to parse config {}", path.display()))
}

fn default_color() -> String {
    "auto".into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn network_is_disabled_by_default() {
        assert!(!AutoConfig::default().allow_network);
    }
}
