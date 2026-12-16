//! Versioned deterministic snapshot import/export.
use contract_model::Workspace;
use thiserror::Error;
/// Snapshot rejection.
#[derive(Debug, Error)]
pub enum SnapshotError {
    /// Invalid JSON.
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    /// Invalid workspace.
    #[error(transparent)]
    Workspace(#[from] portfolio_context::PortfolioError),
}
/// Events emitted by the WorkspaceSnapshot aggregate.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SnapshotEvent {
    /// A validated workspace snapshot was exported.
    Exported {
        /// Validated snapshot contract version.
        version: u32,
        /// Serialized snapshot size.
        bytes: usize,
    },
    /// A validated workspace snapshot was imported.
    Imported {
        /// Imported snapshot contract version.
        version: u32,
    },
}
/// Outbound Persistence context event port.
pub trait SnapshotPort {
    /// Publish one accepted snapshot event.
    fn publish(&mut self, event: SnapshotEvent);
}
/// Export accepted state.
pub fn export(value: &Workspace) -> Result<String, SnapshotError> {
    portfolio_context::validate(value)?;
    Ok(serde_json::to_string(value)?)
}
/// Export a snapshot and publish its bounded persistence event.
pub fn export_and_emit<P: SnapshotPort>(
    value: &Workspace,
    port: &mut P,
) -> Result<String, SnapshotError> {
    let json = export(value)?;
    port.publish(SnapshotEvent::Exported {
        version: value.version,
        bytes: json.len(),
    });
    Ok(json)
}
/// Parse and validate before a caller replaces accepted state.
pub fn import(text: &str) -> Result<Workspace, SnapshotError> {
    let value: Workspace = serde_json::from_str(text)?;
    portfolio_context::validate(&value)?;
    Ok(value)
}
/// Import a snapshot and publish only after complete aggregate validation.
pub fn import_and_emit<P: SnapshotPort>(
    text: &str,
    port: &mut P,
) -> Result<Workspace, SnapshotError> {
    let value = import(text)?;
    port.publish(SnapshotEvent::Imported {
        version: value.version,
    });
    Ok(value)
}
#[cfg(test)]
mod tests {
    use super::*;
    use contract_model::{Answer, CoherenceLease, Provenance, Requirement};

    fn forged_completion() -> Workspace {
        Workspace {
            version: 2,
            title: "Bounded import".into(),
            closes_at: "2026-12-20T12:00:00Z".into(),
            requirements: vec![Requirement {
                id: "R-01".into(),
                text: "Provide a supported response".into(),
                review_minutes: 10,
                failure_probability: 0.2,
                provenance: Provenance::Observed,
            }],
            answers: vec![Answer {
                id: "A-01".into(),
                requirement_id: "R-01".into(),
                text: "Unreviewed answer".into(),
                evidence_ids: vec![],
            }],
            changes: vec![],
            revisions: vec![],
            completed_requirement_ids: vec!["R-01".into()],
            coherence: CoherenceLease {
                source_hash: String::new(),
                epoch: 0,
                requirement_ids: vec![],
            },
            evidence_facts: vec![],
            prior_episodes: vec![],
            receipt: None,
        }
    }

    #[test]
    fn malformed_import_is_rejected() {
        assert!(import("{").is_err())
    }
    #[test]
    fn rejected_import_emits_nothing() {
        #[derive(Default)]
        struct Events(Vec<SnapshotEvent>);
        impl SnapshotPort for Events {
            fn publish(&mut self, event: SnapshotEvent) {
                self.0.push(event);
            }
        }
        let mut events = Events::default();
        assert!(import_and_emit("{", &mut events).is_err());
        assert!(events.0.is_empty());
    }

    #[test]
    fn forged_completion_import_is_rejected_before_state_replace() {
        let json = serde_json::to_string(&forged_completion()).unwrap();
        assert!(matches!(
            import(&json),
            Err(SnapshotError::Workspace(
                portfolio_context::PortfolioError::ForgedCompletion
            ))
        ));
    }
}
