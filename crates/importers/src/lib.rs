use anyhow::{Context, Result};
use auto_domain::{ProjectKind, ProjectProfile};
use std::path::Path;

pub fn inspect_project(path: &Path) -> Result<ProjectProfile> {
    let name = path
        .file_name()
        .and_then(|value| value.to_str())
        .unwrap_or("workspace")
        .to_string();

    let mut profile = ProjectProfile::unknown(name);

    if path.join("Cargo.toml").exists() {
        profile.kind = ProjectKind::Rust;
        profile.evidence.push("Cargo.toml".into());
    } else if path.join("package.json").exists() {
        profile.kind = ProjectKind::Node;
        profile.evidence.push("package.json".into());
    } else if path.join("pyproject.toml").exists() {
        profile.kind = ProjectKind::Python;
        profile.evidence.push("pyproject.toml".into());
    }

    std::fs::metadata(path).with_context(|| format!("cannot inspect {}", path.display()))?;
    Ok(profile)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_this_workspace_as_rust() {
        let profile = inspect_project(
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../..")
                .as_path(),
        )
        .expect("workspace should be inspectable");

        assert_eq!(profile.kind, ProjectKind::Rust);
    }
}
