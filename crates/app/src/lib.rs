use anyhow::Result;
use auto_domain::ProjectProfile;
use auto_importers::inspect_project;
use auto_policy::{Capability, RuntimeKind, evaluate};
use std::path::Path;

pub fn import_profile(path: &Path) -> Result<ProjectProfile> {
    inspect_project(path)
}

pub fn policy_explanation(runtime: RuntimeKind, capabilities: &[Capability]) -> String {
    let decision = evaluate(runtime, capabilities);
    let (prefix, label) = if decision.allowed {
        ("✅", "allowed")
    } else {
        ("❌", "denied")
    };

    format!("{} {}: {}", prefix, label, decision.reason)
}

pub fn required_eval_checks_json() -> Result<String> {
    let checks = auto_evolution::required_checks();
    Ok(serde_json::to_string_pretty(&checks)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_policy_explanation_formatting() {
        let allowed = policy_explanation(RuntimeKind::Rpc, &[Capability::ReadWorkspace]);
        assert!(allowed.contains("✅"));
        assert!(allowed.contains("allowed"));

        let denied = policy_explanation(RuntimeKind::Wasm, &[Capability::Network]);
        assert!(denied.contains("❌"));
        assert!(denied.contains("denied"));
    }
}
