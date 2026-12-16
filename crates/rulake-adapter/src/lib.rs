//! Executed cache-coherence adapter derived from ruvnet/RuLake.
use serde::{Deserialize, Serialize};
use thiserror::Error;
/// Cache lease binding a result to source identity and epoch.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct Lease {
    /// Source hash.
    pub source_hash: String,
    /// Monotonic source epoch.
    pub epoch: u64,
    /// Cached requirement ids.
    pub requirement_ids: Vec<String>,
}
/// Stale cache rejection.
#[derive(Debug, Error, Eq, PartialEq)]
pub enum LeaseError {
    /// Source or epoch differs.
    #[error("cached impacts are stale for the accepted source")]
    Stale,
}
/// Read only when source hash and epoch still match.
pub fn read<'a>(
    lease: &'a Lease,
    source_hash: &str,
    epoch: u64,
) -> Result<&'a [String], LeaseError> {
    if lease.source_hash == source_hash && lease.epoch == epoch {
        Ok(&lease.requirement_ids)
    } else {
        Err(LeaseError::Stale)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stale_epoch_is_rejected() {
        let l = Lease {
            source_hash: "h".into(),
            epoch: 2,
            requirement_ids: vec![],
        };
        assert_eq!(read(&l, "h", 3), Err(LeaseError::Stale))
    }
}
