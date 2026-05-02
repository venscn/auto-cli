use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProjectKind {
    Rust,
    Node,
    Python,
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectProfile {
    pub name: String,
    pub kind: ProjectKind,
    pub evidence: Vec<String>,
}

impl ProjectProfile {
    pub fn unknown(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            kind: ProjectKind::Unknown,
            evidence: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EvalScore {
    pub total: u16,
    pub max: u16,
    pub checks: Vec<EvalCheck>,
}

impl EvalScore {
    pub fn passing(&self) -> bool {
        self.total == self.max && self.checks.iter().all(|check| check.passed)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EvalCheck {
    pub name: String,
    pub passed: bool,
    pub points: u16,
    pub max_points: u16,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eval_score_requires_all_checks_to_pass() {
        let score = EvalScore {
            total: 10,
            max: 10,
            checks: vec![EvalCheck {
                name: "build".into(),
                passed: false,
                points: 10,
                max_points: 10,
            }],
        };

        assert!(!score.passing());
    }
}
