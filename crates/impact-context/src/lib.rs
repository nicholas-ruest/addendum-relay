//! Explainable change-to-requirement impact graph.
use contract_model::{Change, Impact, Requirement};
use std::collections::BTreeSet;
fn terms(text: &str) -> BTreeSet<String> {
    text.split(|c: char| !c.is_alphanumeric())
        .filter(|w| w.len() > 3)
        .map(str::to_lowercase)
        .collect()
}
/// Build deterministic, explainable impact edges.
#[must_use]
pub fn connect(changes: &[Change], requirements: &[Requirement]) -> Vec<Impact> {
    let mut out = Vec::new();
    for c in changes {
        let ct = terms(&c.text);
        for r in requirements {
            let rt = terms(&r.text);
            let reasons: Vec<_> = ct.intersection(&rt).cloned().collect();
            let denom = ct.len().min(rt.len()).max(1) as f64;
            let strength = reasons.len() as f64 / denom;
            if strength > 0.0 {
                out.push(Impact {
                    change_id: c.id.clone(),
                    requirement_id: r.id.clone(),
                    strength,
                    reasons,
                })
            }
        }
    }
    out.sort_by(|a, b| {
        b.strength
            .total_cmp(&a.strength)
            .then_with(|| a.requirement_id.cmp(&b.requirement_id))
    });
    out
}
#[cfg(test)]
mod tests {
    use super::*;
    use contract_model::Provenance;
    #[test]
    fn edge_explains_shared_terms() {
        let c = Change {
            id: "C".into(),
            text: "Accessibility deadline changed".into(),
            source: "x".into(),
            observed_at: "2026-12-15".into(),
        };
        let r = Requirement {
            id: "R".into(),
            text: "Submit accessibility plan".into(),
            review_minutes: 1,
            failure_probability: 0.2,
            provenance: Provenance::Observed,
        };
        assert_eq!(connect(&[c], &[r])[0].reasons, vec!["accessibility"]);
    }
}
