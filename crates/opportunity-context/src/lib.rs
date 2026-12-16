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

/// Domain events emitted after the opportunity aggregate accepts a command.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum OpportunityEvent {
    /// A bounded opportunity identity entered the workspace.
    Defined {
        /// Stable opportunity key.
        key: String,
        /// Declared closing instant.
        closes_at: String,
    },
}

/// Outbound event port owned by the Opportunity context.
pub trait OpportunityPort {
    /// Publish one accepted opportunity event.
    fn publish(&mut self, event: OpportunityEvent);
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

/// Define an opportunity and publish its domain event only after validation.
pub fn define_and_emit<P: OpportunityPort>(
    key: &str,
    title: &str,
    closes_at: &str,
    port: &mut P,
) -> Result<Opportunity, OpportunityError> {
    let opportunity = define(key, title, closes_at)?;
    port.publish(OpportunityEvent::Defined {
        key: opportunity.key.clone(),
        closes_at: opportunity.closes_at.clone(),
    });
    Ok(opportunity)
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
    #[test]
    fn accepted_definition_emits_once() {
        #[derive(Default)]
        struct Events(Vec<OpportunityEvent>);
        impl OpportunityPort for Events {
            fn publish(&mut self, event: OpportunityEvent) {
                self.0.push(event);
            }
        }
        let mut events = Events::default();
        define_and_emit("bid-1", "Bid", "2026-12-20T12:00:00Z", &mut events).unwrap();
        assert_eq!(events.0.len(), 1);
    }
}
