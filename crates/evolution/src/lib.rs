use auto_domain::{EvalCheck, EvalScore};

pub fn baseline_score(checks: Vec<EvalCheck>) -> EvalScore {
    // Optimization: Calculate total and max in a single pass to avoid redundant iterations.
    // This reduces the complexity from two O(n) passes to one O(n) pass.
    let (total, max) = checks.iter().fold((0, 0), |(acc_total, acc_max), check| {
        (acc_total + check.points, acc_max + check.max_points)
    });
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

    #[test]
    fn baseline_score_calculates_correctly() {
        let checks = vec![
            EvalCheck {
                name: "one".into(),
                passed: true,
                points: 10,
                max_points: 10,
            },
            EvalCheck {
                name: "two".into(),
                passed: false,
                points: 5,
                max_points: 10,
            },
        ];
        let score = baseline_score(checks);
        assert_eq!(score.total, 15);
        assert_eq!(score.max, 20);
    }
}
