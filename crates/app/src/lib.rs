use anyhow::Result;
use auto_domain::ProjectProfile;
use auto_importers::inspect_project;
use auto_policy::{Capability, RuntimeKind, evaluate};
use std::path::Path;

pub fn import_profile(path: &Path) -> Result<ProjectProfile> {
    inspect_project(path)
}

pub fn policy_explanation(runtime: RuntimeKind, capabilities: &[Capability]) -> String {
    if capabilities.is_empty() {
        let decision = evaluate(runtime, &[]);
        return format!(
            "{}: {}",
            if decision.allowed {
                "✅ allowed"
            } else {
                "❌ denied"
            },
            decision.reason
        );
    }

    let mut output = String::new();
    for cap in capabilities {
        let decision = evaluate(runtime.clone(), std::slice::from_ref(cap));
        let line = format!(
            "{:?}: {}\n",
            cap,
            if decision.allowed {
                format!("✅ allowed ({})", decision.reason)
            } else {
                format!("❌ denied ({})", decision.reason)
            }
        );
        output.push_str(&line);
    }
    output.trim_end().to_string()
}

pub fn required_eval_checks_json() -> Result<String> {
    let checks = auto_evolution::required_checks();
    Ok(serde_json::to_string_pretty(&checks)?)
}
