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
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn partitions_are_explicit() {
        assert!(ingest("E1", "predicted", "x").is_err());
        assert_eq!(ingest("E1", "frozen", "x").unwrap().digest.len(), 64);
    }
}
