//! Immutable evidence records and source hashes.
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use thiserror::Error;

/// Immutable evidence item.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct Evidence {
    /// Stable identifier.
    pub id: String,
    /// Frozen or live partition.
    pub partition: String,
    /// Source digest.
    pub digest: String,
    /// Bounded text.
    pub text: String,
}
/// Events emitted by the Evidence aggregate.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum EvidenceEvent {
    /// Immutable source evidence was accepted and hashed.
    Ingested {
        /// Stable evidence identity.
        id: String,
        /// Accepted authority partition.
        partition: String,
        /// Deterministic content digest.
        digest: String,
    },
}
/// Outbound Evidence event port.
pub trait EvidencePort {
    /// Publish one accepted evidence event.
    fn publish(&mut self, event: EvidenceEvent);
}
/// Evidence rejection.
#[derive(Debug, Error, Eq, PartialEq)]
pub enum EvidenceError {
    /// Invalid content.
    #[error("evidence must be non-empty, bounded, and frozen or live")]
    Invalid,
}
/// Ingest and hash a source item.
pub fn ingest(id: &str, partition: &str, text: &str) -> Result<Evidence, EvidenceError> {
    if id.trim().is_empty()
        || text.trim().is_empty()
        || text.len() > 200_000
        || !matches!(partition, "frozen" | "live")
    {
        return Err(EvidenceError::Invalid);
    }
    let digest = format!("{:x}", Sha256::digest(text.as_bytes()));
    Ok(Evidence {
        id: id.into(),
        partition: partition.into(),
        digest,
        text: text.into(),
    })
}
/// Ingest evidence and publish its stable identity after acceptance.
pub fn ingest_and_emit<P: EvidencePort>(
    id: &str,
    partition: &str,
    text: &str,
    port: &mut P,
) -> Result<Evidence, EvidenceError> {
    let evidence = ingest(id, partition, text)?;
    port.publish(EvidenceEvent::Ingested {
        id: evidence.id.clone(),
        partition: evidence.partition.clone(),
        digest: evidence.digest.clone(),
    });
    Ok(evidence)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn partitions_are_explicit() {
        assert!(ingest("E1", "predicted", "x").is_err());
        assert_eq!(ingest("E1", "frozen", "x").unwrap().digest.len(), 64);
    }
    #[test]
    fn accepted_evidence_emits_digest() {
        #[derive(Default)]
        struct Events(Vec<EvidenceEvent>);
        impl EvidencePort for Events {
            fn publish(&mut self, event: EvidenceEvent) {
                self.0.push(event);
            }
        }
        let mut events = Events::default();
        let evidence = ingest_and_emit("E1", "frozen", "source", &mut events).unwrap();
        assert!(
            matches!(&events.0[0], EvidenceEvent::Ingested { digest, .. } if digest == &evidence.digest)
        );
    }
}
