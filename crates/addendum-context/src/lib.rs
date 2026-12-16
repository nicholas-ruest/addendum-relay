//! Addendum change boundary.
use contract_model::Change;
use std::collections::HashSet;
use thiserror::Error;
/// Addendum rejection.
#[derive(Debug, Error, Eq, PartialEq)]
pub enum AddendumError {
    /// Invalid or duplicate change.
    #[error("changes must be unique, timestamped, non-empty, and bounded")]
    Invalid,
}
/// Events emitted by the Addendum aggregate.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum AddendumEvent {
    /// A bounded observed change set was accepted.
    Accepted {
        /// Accepted bounded-change identities.
        change_ids: Vec<String>,
    },
}
/// Outbound Addendum context event port.
pub trait AddendumPort {
    /// Publish one accepted addendum event.
    fn publish(&mut self, event: AddendumEvent);
}
/// Validate an observed change set.
pub fn validate(changes: &[Change]) -> Result<(), AddendumError> {
    let mut ids = HashSet::new();
    for c in changes {
        if c.id.trim().is_empty()
            || !ids.insert(&c.id)
            || c.text.trim().is_empty()
            || c.text.len() > 20_000
            || c.source.trim().is_empty()
            || c.observed_at.len() < 10
        {
            return Err(AddendumError::Invalid);
        }
    }
    Ok(())
}
/// Validate an addendum and emit its stable change identities.
pub fn validate_and_emit<P: AddendumPort>(
    changes: &[Change],
    port: &mut P,
) -> Result<(), AddendumError> {
    validate(changes)?;
    port.publish(AddendumEvent::Accepted {
        change_ids: changes.iter().map(|change| change.id.clone()).collect(),
    });
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn accepts_timestamped_change() {
        assert!(
            validate(&[Change {
                id: "C1".into(),
                text: "Deadline changed".into(),
                source: "addendum-2".into(),
                observed_at: "2026-12-15T14:00:00Z".into()
            }])
            .is_ok()
        )
    }
    #[test]
    fn accepted_addendum_emits_change_ids() {
        #[derive(Default)]
        struct Events(Vec<AddendumEvent>);
        impl AddendumPort for Events {
            fn publish(&mut self, event: AddendumEvent) {
                self.0.push(event);
            }
        }
        let change = Change {
            id: "C1".into(),
            text: "Deadline changed".into(),
            source: "addendum-2".into(),
            observed_at: "2026-12-15T14:00:00Z".into(),
        };
        let mut events = Events::default();
        validate_and_emit(&[change], &mut events).unwrap();
        assert_eq!(events.0.len(), 1);
    }
}
