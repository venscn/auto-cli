use anyhow::Result;
use auto_domain::ProjectProfile;
use auto_importers::inspect_project;
use auto_policy::{Capability, RuntimeKind, evaluate_one};
use std::path::Path;

pub fn import_profile(path: &Path) -> Result<ProjectProfile> {
    inspect_project(path)
}

pub fn policy_explanation(runtime: RuntimeKind, capabilities: &[Capability]) -> String {
    if capabilities.is_empty() {
        return "No capabilities requested.".to_string();
    }

    capabilities
        .iter()
        .map(|cap| {
            let decision = evaluate_one(runtime.clone(), cap);
            let status = if decision.allowed { "✅" } else { "❌" };
            format!("{status} {cap:?}: {}", decision.reason)
        })
        .collect::<Vec<_>>()
        .join("\n")
}

pub fn required_eval_checks_json() -> Result<String> {
    let checks = auto_evolution::required_checks();
    Ok(serde_json::to_string_pretty(&checks)?)
}
