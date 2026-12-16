//! Executed multi-version coherence bridge derived from ruvnet/RuLake.
//!
//! The bridge preserves RuLake's source-identity, epoch, dependency-set, and
//! append-only lineage semantics without importing its storage runtime into WASM.
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;
use thiserror::Error;

/// Cache lease binding an impact projection to an accepted source version.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct Lease {
    /// Source hash.
    pub source_hash: String,
    /// Monotonic source epoch.
    pub epoch: u64,
    /// Cached requirement ids.
    pub requirement_ids: Vec<String>,
}

/// One append-only lease version with a verifiable parent and dependency digest.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct Version {
    /// Accepted lease.
    pub lease: Lease,
    /// Previous accepted source hash, if any.
    pub parent_source_hash: Option<String>,
    /// Digest of the normalized dependency set.
    pub dependency_digest: String,
}

/// Multi-version coherence index used by the application service.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct LeaseBook {
    versions: Vec<Version>,
}

/// Coherence rejection.
#[derive(Debug, Error, Eq, PartialEq)]
pub enum LeaseError {
    /// Source or epoch differs from the requested accepted version.
    #[error("cached impacts are stale for the accepted source")]
    Stale,
    /// Epochs must advance monotonically.
    #[error("coherence epoch regressed or was reused")]
    Regressed,
    /// The dependency projection differs from the accepted lease.
    #[error("coherence dependency set diverged from the accepted projection")]
    Divergent,
    /// Lease content is empty, duplicated, or otherwise malformed.
    #[error("coherence lease is malformed")]
    Invalid,
}

impl LeaseBook {
    /// Create an empty append-only lease book.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Append a new version after normalizing dependencies and checking lineage.
    pub fn append(&mut self, mut lease: Lease) -> Result<&Version, LeaseError> {
        normalize(&mut lease)?;
        if let Some(previous) = self.versions.last() {
            if lease.epoch <= previous.lease.epoch {
                return Err(LeaseError::Regressed);
            }
            if lease.source_hash == previous.lease.source_hash {
                return Err(LeaseError::Invalid);
            }
        }
        let version = Version {
            dependency_digest: dependency_digest(&lease.requirement_ids),
            parent_source_hash: self
                .versions
                .last()
                .map(|previous| previous.lease.source_hash.clone()),
            lease,
        };
        self.versions.push(version);
        self.versions.last().ok_or(LeaseError::Invalid)
    }

    /// Resolve an exact accepted version and prove dependency-set coherence.
    pub fn resolve(
        &self,
        source_hash: &str,
        epoch: u64,
        required_ids: &[String],
    ) -> Result<&Version, LeaseError> {
        let version = self
            .versions
            .iter()
            .find(|version| {
                version.lease.source_hash == source_hash && version.lease.epoch == epoch
            })
            .ok_or(LeaseError::Stale)?;
        let mut normalized = required_ids.to_vec();
        normalize_ids(&mut normalized)?;
        if dependency_digest(&normalized) != version.dependency_digest {
            return Err(LeaseError::Divergent);
        }
        Ok(version)
    }

    /// Return the immutable version history for audit/export.
    #[must_use]
    pub fn versions(&self) -> &[Version] {
        &self.versions
    }
}

/// Compatibility read boundary used by callers that hold one lease.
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

fn normalize(lease: &mut Lease) -> Result<(), LeaseError> {
    if lease.source_hash.len() < 16 || lease.epoch == 0 {
        return Err(LeaseError::Invalid);
    }
    normalize_ids(&mut lease.requirement_ids)
}

fn normalize_ids(ids: &mut [String]) -> Result<(), LeaseError> {
    if ids.is_empty() || ids.iter().any(|id| id.trim().is_empty()) {
        return Err(LeaseError::Invalid);
    }
    ids.sort();
    if ids.windows(2).any(|pair| pair[0] == pair[1]) {
        return Err(LeaseError::Invalid);
    }
    Ok(())
}

fn dependency_digest(ids: &[String]) -> String {
    let unique = ids.iter().collect::<BTreeSet<_>>();
    let mut hasher = Sha256::new();
    for id in unique {
        hasher.update(id.as_bytes());
        hasher.update([0]);
    }
    format!("{:x}", hasher.finalize())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lease(hash: &str, epoch: u64, ids: &[&str]) -> Lease {
        Lease {
            source_hash: hash.into(),
            epoch,
            requirement_ids: ids.iter().map(|id| (*id).into()).collect(),
        }
    }

    #[test]
    fn append_builds_parent_lineage_and_normalizes_dependencies() {
        let mut book = LeaseBook::new();
        book.append(lease("0123456789abcdef", 1, &["R-02", "R-01"]))
            .unwrap();
        let next = book
            .append(lease("fedcba9876543210", 2, &["R-03"]))
            .unwrap();
        assert_eq!(next.parent_source_hash.as_deref(), Some("0123456789abcdef"));
        assert_eq!(book.versions()[0].lease.requirement_ids, ["R-01", "R-02"]);
    }

    #[test]
    fn stale_epoch_and_regression_are_rejected() {
        let mut book = LeaseBook::new();
        book.append(lease("0123456789abcdef", 2, &["R-01"]))
            .unwrap();
        assert_eq!(
            book.resolve("0123456789abcdef", 3, &["R-01".into()]),
            Err(LeaseError::Stale)
        );
        assert_eq!(
            book.append(lease("fedcba9876543210", 1, &["R-02"])),
            Err(LeaseError::Regressed)
        );
    }

    #[test]
    fn dependency_divergence_is_rejected() {
        let mut book = LeaseBook::new();
        book.append(lease("0123456789abcdef", 1, &["R-01", "R-02"]))
            .unwrap();
        assert_eq!(
            book.resolve("0123456789abcdef", 1, &["R-01".into()]),
            Err(LeaseError::Divergent)
        );
    }

    #[test]
    fn duplicate_dependencies_fail_closed() {
        let mut book = LeaseBook::new();
        assert_eq!(
            book.append(lease("0123456789abcdef", 1, &["R-01", "R-01"])),
            Err(LeaseError::Invalid)
        );
    }

    #[test]
    fn pinned_upstream_contract_fixture_is_attributable() {
        let fixture = include_str!("../fixtures/bridge-contract.json");
        assert!(fixture.contains("c4fe056966917de91021d1f4d45c62d3fd4de94e"));
        assert!(fixture.contains("crates/core/src/bundle.rs"));
        assert!(fixture.contains("crates/core/src/cache.rs"));
        assert!(fixture.contains("append-only versions"));
    }
}
