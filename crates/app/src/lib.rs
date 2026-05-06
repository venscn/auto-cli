use anyhow::Result;
use auto_domain::ProjectProfile;
use auto_importers::inspect_project;
use auto_policy::{Capability, RuntimeKind};
use std::path::Path;

pub fn import_profile(path: &Path) -> Result<ProjectProfile> {
    inspect_project(path)
}

pub fn policy_explanation(runtime: RuntimeKind, capabilities: &[Capability]) -> String {
    if capabilities.is_empty() {
        return "No capabilities requested.".to_string();
    }

    let mut explanation = String::new();
    for (i, cap) in capabilities.iter().enumerate() {
        let decision = auto_policy::evaluate_one(&runtime, cap);
        let status = if decision.allowed {
            "✅ allowed"
        } else {
            "❌ denied"
        };
        explanation.push_str(&format!(
            "{:?}: {} ({})",
            cap, status, decision.reason
        ));
        if i < capabilities.len() - 1 {
            explanation.push('\n');
        }
    }
    explanation
}

pub fn required_eval_checks_json() -> Result<String> {
    let checks = auto_evolution::required_checks();
    Ok(serde_json::to_string_pretty(&checks)?)
}
