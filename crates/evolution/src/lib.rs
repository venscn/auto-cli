use auto_domain::{EvalCheck, EvalScore};

pub fn baseline_score(checks: Vec<EvalCheck>) -> EvalScore {
    let total = checks.iter().map(|check| check.points).sum();
    let max = checks.iter().map(|check| check.max_points).sum();
    EvalScore { total, max, checks }
}

pub fn required_checks() -> Vec<&'static str> {
    vec!["format", "clippy", "tests", "docs", "smoke"]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn required_checks_include_smoke() {
        assert!(required_checks().contains(&"smoke"));
    }
}
