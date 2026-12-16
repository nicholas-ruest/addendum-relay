//! Transactional frozen/live fact bridge derived from ruvnet/FACT.
//!
//! The bridge retains FACT's authority partitions, immutable static corpus,
//! deterministic live projection, conflict rejection, audit events, and rollback.
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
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

/// Typed authority partition.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Partition {
    /// Immutable solicitation corpus.
    Frozen,
    /// Replaceable clarification projection.
    Live,
}

/// Auditable fact-store mutation.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct FactEvent {
    /// Monotonic mutation sequence.
    pub sequence: u64,
    /// Changed identity.
    pub id: String,
    /// Authority partition.
    pub partition: Partition,
    /// Previous live value, when a live projection was replaced.
    pub previous_value: Option<String>,
    /// Accepted value.
    pub accepted_value: String,
}

/// Recoverable transaction checkpoint.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Checkpoint(usize);

/// Transactional FACT-style store.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct FactStore {
    frozen: BTreeMap<String, String>,
    live: BTreeMap<String, String>,
    events: Vec<FactEvent>,
}

/// Fact merge rejection.
#[derive(Debug, Error, Eq, PartialEq)]
pub enum FactError {
    /// A live fact attempted to overwrite frozen evidence.
    #[error("live facts cannot overwrite frozen solicitation evidence")]
    Overwrite,
    /// A frozen identity was redefined with different content.
    #[error("frozen solicitation evidence is immutable")]
    FrozenMutation,
    /// The fact or partition is malformed.
    #[error("fact identity, partition, or value is malformed")]
    Invalid,
}

impl FactStore {
    /// Create an empty partitioned store.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Import an existing deterministic snapshot through the same invariants.
    pub fn from_facts(facts: &[Fact]) -> Result<Self, FactError> {
        let mut store = Self::new();
        for fact in facts {
            store.insert(fact.clone())?;
        }
        Ok(store)
    }

    /// Begin a recoverable transaction.
    #[must_use]
    pub fn checkpoint(&self) -> Checkpoint {
        Checkpoint(self.events.len())
    }

    /// Insert or replace a fact while enforcing authority and recording lineage.
    pub fn insert(&mut self, fact: Fact) -> Result<&FactEvent, FactError> {
        validate(&fact)?;
        let partition = parse_partition(&fact.partition)?;
        let previous_value = match partition {
            Partition::Frozen => {
                if let Some(existing) = self.frozen.get(&fact.id) {
                    if existing != &fact.value {
                        return Err(FactError::FrozenMutation);
                    }
                    return self.events.last().ok_or(FactError::Invalid);
                }
                self.frozen.insert(fact.id.clone(), fact.value.clone());
                None
            }
            Partition::Live => {
                if self.frozen.contains_key(&fact.id) {
                    return Err(FactError::Overwrite);
                }
                self.live.insert(fact.id.clone(), fact.value.clone())
            }
        };
        self.events.push(FactEvent {
            sequence: self.events.len() as u64 + 1,
            id: fact.id,
            partition,
            previous_value,
            accepted_value: fact.value,
        });
        self.events.last().ok_or(FactError::Invalid)
    }

    /// Roll back all mutations after a checkpoint.
    pub fn rollback(&mut self, checkpoint: Checkpoint) -> Result<(), FactError> {
        if checkpoint.0 > self.events.len() {
            return Err(FactError::Invalid);
        }
        while self.events.len() > checkpoint.0 {
            let event = self.events.pop().ok_or(FactError::Invalid)?;
            match event.partition {
                Partition::Frozen => {
                    self.frozen.remove(&event.id);
                }
                Partition::Live => match event.previous_value {
                    Some(previous) => {
                        self.live.insert(event.id, previous);
                    }
                    None => {
                        self.live.remove(&event.id);
                    }
                },
            }
        }
        Ok(())
    }

    /// Resolve a fact with frozen authority taking precedence.
    #[must_use]
    pub fn resolve(&self, id: &str) -> Option<Fact> {
        self.frozen
            .get(id)
            .map(|value| Fact {
                id: id.into(),
                partition: "frozen".into(),
                value: value.clone(),
            })
            .or_else(|| {
                self.live.get(id).map(|value| Fact {
                    id: id.into(),
                    partition: "live".into(),
                    value: value.clone(),
                })
            })
    }

    /// Export the deterministic frozen-then-live projection.
    #[must_use]
    pub fn snapshot(&self) -> Vec<Fact> {
        self.frozen
            .iter()
            .map(|(id, value)| Fact {
                id: id.clone(),
                partition: "frozen".into(),
                value: value.clone(),
            })
            .chain(self.live.iter().map(|(id, value)| Fact {
                id: id.clone(),
                partition: "live".into(),
                value: value.clone(),
            }))
            .collect()
    }

    /// Return the immutable audit stream.
    #[must_use]
    pub fn events(&self) -> &[FactEvent] {
        &self.events
    }
}

/// Compatibility mutation boundary for callers holding a vector snapshot.
pub fn insert(facts: &mut Vec<Fact>, fact: Fact) -> Result<(), FactError> {
    let mut store = FactStore::from_facts(facts)?;
    store.insert(fact)?;
    *facts = store.snapshot();
    Ok(())
}

fn validate(fact: &Fact) -> Result<(), FactError> {
    if fact.id.trim().is_empty()
        || fact.id.len() > 256
        || fact.value.trim().is_empty()
        || fact.value.len() > 200_000
    {
        return Err(FactError::Invalid);
    }
    parse_partition(&fact.partition).map(|_| ())
}

fn parse_partition(value: &str) -> Result<Partition, FactError> {
    match value {
        "frozen" => Ok(Partition::Frozen),
        "live" => Ok(Partition::Live),
        _ => Err(FactError::Invalid),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fact(id: &str, partition: &str, value: &str) -> Fact {
        Fact {
            id: id.into(),
            partition: partition.into(),
            value: value.into(),
        }
    }

    #[test]
    fn live_cannot_replace_frozen() {
        let mut store = FactStore::new();
        store.insert(fact("deadline", "frozen", "old")).unwrap();
        assert_eq!(
            store.insert(fact("deadline", "live", "new")),
            Err(FactError::Overwrite)
        );
    }

    #[test]
    fn frozen_redefinition_fails_closed() {
        let mut store = FactStore::new();
        store.insert(fact("scope", "frozen", "one")).unwrap();
        assert_eq!(
            store.insert(fact("scope", "frozen", "two")),
            Err(FactError::FrozenMutation)
        );
    }

    #[test]
    fn live_replacement_is_audited_and_rollback_restores_prior_value() {
        let mut store = FactStore::new();
        store.insert(fact("clarification", "live", "v1")).unwrap();
        let checkpoint = store.checkpoint();
        store.insert(fact("clarification", "live", "v2")).unwrap();
        assert_eq!(store.events()[1].previous_value.as_deref(), Some("v1"));
        store.rollback(checkpoint).unwrap();
        assert_eq!(store.resolve("clarification").unwrap().value, "v1");
    }

    #[test]
    fn invalid_partition_is_rejected() {
        let mut store = FactStore::new();
        assert_eq!(
            store.insert(fact("x", "predicted", "value")),
            Err(FactError::Invalid)
        );
    }

    #[test]
    fn pinned_upstream_contract_fixture_is_attributable() {
        let fixture = include_str!("../fixtures/bridge-contract.json");
        assert!(fixture.contains("252d2549c9aae091eaf6595d6d6b6c2e037b8e4b"));
        assert!(fixture.contains("src/cache/manager.py"));
        assert!(fixture.contains("src/cache/resilience.py"));
        assert!(fixture.contains("transaction checkpoint"));
    }
}
