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
}
