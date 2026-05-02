use auto_domain::{EvalCheck, EvalScore};

pub fn passing_score(name: impl Into<String>) -> EvalScore {
    EvalScore {
        total: 1,
        max: 1,
        checks: vec![EvalCheck {
            name: name.into(),
            passed: true,
            points: 1,
            max_points: 1,
        }],
    }
}
