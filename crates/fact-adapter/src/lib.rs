//! Static-source/live-fact partition derived from ruvnet/FACT.
use serde::{Deserialize, Serialize};
use thiserror::Error;
/// A fact with explicit authority partition.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct Fact {
    /// Fact id.
    pub id: String,
    /// Frozen solicitation or live clarification.
    pub partition: String,
    /// Content.
    pub value: String,
}
/// Fact merge rejection.
#[derive(Debug, Error, Eq, PartialEq)]
pub enum FactError {
    /// A live fact attempted to overwrite frozen evidence.
    #[error("live facts cannot overwrite frozen solicitation evidence")]
    Overwrite,
}
/// Insert a fact while protecting the frozen corpus.
pub fn insert(facts: &mut Vec<Fact>, fact: Fact) -> Result<(), FactError> {
    if fact.partition == "live"
        && facts
            .iter()
            .any(|f| f.id == fact.id && f.partition == "frozen")
    {
        return Err(FactError::Overwrite);
    }
    facts.retain(|f| !(f.id == fact.id && f.partition == fact.partition));
    facts.push(fact);
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn live_cannot_replace_frozen() {
        let mut f = vec![Fact {
            id: "deadline".into(),
            partition: "frozen".into(),
            value: "old".into(),
        }];
        assert!(
            insert(
                &mut f,
                Fact {
                    id: "deadline".into(),
                    partition: "live".into(),
                    value: "new".into()
                }
            )
            .is_err()
        )
    }
}
