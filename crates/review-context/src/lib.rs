//! Review completion state machine.
use serde::{Deserialize, Serialize};
use thiserror::Error;
/// Review status.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    /// Awaiting work.
    Open,
    /// Evidence inspected.
    Reviewed,
    /// Explicitly deferred.
    Deferred,
}
/// Review item.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct Review {
    /// Requirement id.
    pub requirement_id: String,
    /// State.
    pub status: Status,
    /// Evidence receipt when reviewed.
    pub receipt: Option<String>,
}
/// Invalid transition.
#[derive(Debug, Error, Eq, PartialEq)]
pub enum ReviewError {
    /// Reviewed state needs receipt.
    #[error("review completion requires an evidence receipt")]
    MissingReceipt,
}
/// Complete a review with an evidence receipt.
pub fn complete(item: &mut Review, receipt: &str) -> Result<(), ReviewError> {
    if receipt.trim().is_empty() {
        return Err(ReviewError::MissingReceipt);
    }
    item.status = Status::Reviewed;
    item.receipt = Some(receipt.into());
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn completion_requires_receipt() {
        let mut r = Review {
            requirement_id: "R1".into(),
            status: Status::Open,
            receipt: None,
        };
        assert!(complete(&mut r, "").is_err())
    }
}
