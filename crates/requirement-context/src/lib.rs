//! Requirement aggregate and invariants.
use contract_model::Requirement;
use std::collections::HashSet;
use thiserror::Error;

/// Requirement-set validation failure.
#[derive(Debug, Error, Eq, PartialEq)]
pub enum RequirementError {
    /// Identifier is empty or repeated.
    #[error("requirement identifiers must be unique and non-empty")]
    Identity,
    /// A field is outside the supported boundary.
    #[error("requirement is outside supported bounds")]
    Bounds,
}

/// Events emitted by the RequirementSet aggregate.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RequirementEvent {
    /// A complete requirement set passed all invariants.
    Accepted {
        /// Accepted requirement identities.
        ids: Vec<String>,
    },
}

/// Outbound Requirement context event port.
pub trait RequirementPort {
    /// Publish an accepted requirement event.
    fn publish(&mut self, event: RequirementEvent);
}

/// Validate the consistency boundary for an opportunity's requirements.
pub fn validate(items: &[Requirement]) -> Result<(), RequirementError> {
    let mut ids = HashSet::new();
    for item in items {
        if item.id.trim().is_empty() || !ids.insert(&item.id) {
            return Err(RequirementError::Identity);
        }
        if item.text.trim().is_empty()
            || item.text.len() > 8_000
            || item.review_minutes == 0
            || item.review_minutes > 480
            || !(0.0..=1.0).contains(&item.failure_probability)
        {
            return Err(RequirementError::Bounds);
        }
    }
    Ok(())
}

/// Validate the aggregate and emit one event containing its stable identities.
pub fn validate_and_emit<P: RequirementPort>(
    items: &[Requirement],
    port: &mut P,
) -> Result<(), RequirementError> {
    validate(items)?;
    port.publish(RequirementEvent::Accepted {
        ids: items.iter().map(|item| item.id.clone()).collect(),
    });
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use contract_model::Provenance;
    #[test]
    fn accepts_one_bounded_requirement() {
        assert!(
            validate(&[Requirement {
                id: "R1".into(),
                text: "Provide accessibility plan".into(),
                review_minutes: 12,
                failure_probability: 0.2,
                provenance: Provenance::Observed
            }])
            .is_ok()
        );
    }
    #[test]
    fn accepted_set_emits_all_ids() {
        #[derive(Default)]
        struct Events(Vec<RequirementEvent>);
        impl RequirementPort for Events {
            fn publish(&mut self, event: RequirementEvent) {
                self.0.push(event);
            }
        }
        let item = Requirement {
            id: "R1".into(),
            text: "Provide plan".into(),
            review_minutes: 12,
            failure_probability: 0.2,
            provenance: Provenance::Observed,
        };
        let mut events = Events::default();
        validate_and_emit(&[item], &mut events).unwrap();
        assert_eq!(
            events.0,
            vec![RequirementEvent::Accepted {
                ids: vec!["R1".into()]
            }]
        );
    }
}
