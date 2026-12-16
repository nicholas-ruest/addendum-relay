//! Explainable change-to-requirement impact graph.
use contract_model::{Change, Impact, Requirement};
use std::collections::BTreeSet;
fn terms(text: &str) -> BTreeSet<String> {
    text.split(|c: char| !c.is_alphanumeric())
        .filter(|w| w.len() > 3)
        .map(str::to_lowercase)
        .collect()
}
/// Events emitted by the ImpactGraph aggregate.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ImpactEvent {
    /// Explainable edges were projected for accepted inputs.
    Connected {
        /// Number of explainable edges.
        edge_count: usize,
        /// Requirement identities reached by the graph.
        requirement_ids: Vec<String>,
    },
}
/// Outbound Impact context event port.
pub trait ImpactPort {
    /// Publish one graph projection event.
    fn publish(&mut self, event: ImpactEvent);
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
/// Project impacts and publish the deterministic projection summary.
pub fn connect_and_emit<P: ImpactPort>(
    changes: &[Change],
    requirements: &[Requirement],
    port: &mut P,
) -> Vec<Impact> {
    let impacts = connect(changes, requirements);
    port.publish(ImpactEvent::Connected {
        edge_count: impacts.len(),
        requirement_ids: impacts
            .iter()
            .map(|impact| impact.requirement_id.clone())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect(),
    });
    impacts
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
    #[test]
    fn projection_emits_edge_summary() {
        #[derive(Default)]
        struct Events(Vec<ImpactEvent>);
        impl ImpactPort for Events {
            fn publish(&mut self, event: ImpactEvent) {
                self.0.push(event);
            }
        }
        let change = Change {
            id: "C".into(),
            text: "Accessibility changed".into(),
            source: "x".into(),
            observed_at: "2026-12-15".into(),
        };
        let requirement = Requirement {
            id: "R".into(),
            text: "Accessibility plan".into(),
            review_minutes: 1,
            failure_probability: 0.2,
            provenance: Provenance::Observed,
        };
        let mut events = Events::default();
        let impacts = connect_and_emit(&[change], &[requirement], &mut events);
        assert_eq!(impacts.len(), 1);
        assert!(matches!(
            &events.0[0],
            ImpactEvent::Connected { edge_count: 1, .. }
        ));
    }
}
