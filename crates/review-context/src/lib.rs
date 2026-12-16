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
/// Events emitted by the Review aggregate.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ReviewEvent {
    /// A requirement review completed with an evidence receipt.
    Completed {
        /// Completed requirement identity.
        requirement_id: String,
        /// Receipt covering the transition.
        receipt: String,
    },
}
/// Outbound Review context event port.
pub trait ReviewPort {
    /// Publish one completed review event.
    fn publish(&mut self, event: ReviewEvent);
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
/// Complete a review and publish only after the receipt-bearing transition.
pub fn complete_and_emit<P: ReviewPort>(
    item: &mut Review,
    receipt: &str,
    port: &mut P,
) -> Result<(), ReviewError> {
    complete(item, receipt)?;
    port.publish(ReviewEvent::Completed {
        requirement_id: item.requirement_id.clone(),
        receipt: receipt.into(),
    });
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
    #[test]
    fn completion_emits_receipt() {
        #[derive(Default)]
        struct Events(Vec<ReviewEvent>);
        impl ReviewPort for Events {
            fn publish(&mut self, event: ReviewEvent) {
                self.0.push(event);
            }
        }
        let mut review = Review {
            requirement_id: "R1".into(),
            status: Status::Open,
            receipt: None,
        };
        let mut events = Events::default();
        complete_and_emit(&mut review, "receipt", &mut events).unwrap();
        assert_eq!(events.0.len(), 1);
    }
}
