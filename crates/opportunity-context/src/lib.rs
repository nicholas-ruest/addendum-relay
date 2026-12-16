//! Opportunity identity and deadline boundary.
use thiserror::Error;

/// Validated opportunity identity.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Opportunity {
    /// Stable user-supplied key.
    pub key: String,
    /// Human title.
    pub title: String,
    /// Declared closing instant as opaque RFC 3339 text.
    pub closes_at: String,
}

/// Opportunity validation failure.
#[derive(Debug, Error, Eq, PartialEq)]
pub enum OpportunityError {
    /// A required field is missing or too large.
    #[error("opportunity identity is incomplete or oversized")]
    Invalid,
}

/// Construct a bounded opportunity.
pub fn define(key: &str, title: &str, closes_at: &str) -> Result<Opportunity, OpportunityError> {
    if key.trim().is_empty() || title.trim().is_empty() || closes_at.len() < 10 || title.len() > 200
    {
        return Err(OpportunityError::Invalid);
    }
    Ok(Opportunity {
        key: key.trim().to_owned(),
        title: title.trim().to_owned(),
        closes_at: closes_at.to_owned(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_empty_identity() {
        assert_eq!(
            define("", "Bid", "2026-12-20T12:00:00Z"),
            Err(OpportunityError::Invalid)
        );
    }
}
