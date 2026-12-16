//! Answer aggregate with non-destructive revision.
use contract_model::Answer;
use thiserror::Error;
/// Answer edit failure.
#[derive(Debug, Error, Eq, PartialEq)]
pub enum AnswerError {
    /// Missing identity or oversized text.
    #[error("answer edit is invalid")]
    Invalid,
}
/// A revision retaining the prior accepted text.
#[derive(Clone, Debug, PartialEq)]
pub struct Revision {
    /// Edited answer.
    pub current: Answer,
    /// Prior accepted text.
    pub previous_text: String,
}
/// Events emitted by the AnswerRevision aggregate.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum AnswerEvent {
    /// An answer was reopened while retaining its predecessor.
    Reopened {
        /// Stable answer identity.
        answer_id: String,
        /// Linked requirement identity.
        requirement_id: String,
    },
}
/// Outbound Answer context event port.
pub trait AnswerPort {
    /// Publish one accepted answer event.
    fn publish(&mut self, event: AnswerEvent);
}
/// Reopen an answer without erasing its previous accepted text.
pub fn reopen(answer: &Answer, new_text: &str) -> Result<Revision, AnswerError> {
    if answer.id.trim().is_empty()
        || answer.requirement_id.trim().is_empty()
        || new_text.trim().is_empty()
        || new_text.len() > 50_000
    {
        return Err(AnswerError::Invalid);
    }
    let mut current = answer.clone();
    current.text = new_text.into();
    Ok(Revision {
        current,
        previous_text: answer.text.clone(),
    })
}
/// Reopen an answer and emit only after the new revision satisfies invariants.
pub fn reopen_and_emit<P: AnswerPort>(
    answer: &Answer,
    new_text: &str,
    port: &mut P,
) -> Result<Revision, AnswerError> {
    let revision = reopen(answer, new_text)?;
    port.publish(AnswerEvent::Reopened {
        answer_id: revision.current.id.clone(),
        requirement_id: revision.current.requirement_id.clone(),
    });
    Ok(revision)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn revision_keeps_prior_text() {
        let a = Answer {
            id: "A1".into(),
            requirement_id: "R1".into(),
            text: "old".into(),
            evidence_ids: vec![],
        };
        assert_eq!(reopen(&a, "new").unwrap().previous_text, "old")
    }
    #[test]
    fn revision_emits_after_prior_text_is_retained() {
        #[derive(Default)]
        struct Events(Vec<AnswerEvent>);
        impl AnswerPort for Events {
            fn publish(&mut self, event: AnswerEvent) {
                self.0.push(event);
            }
        }
        let answer = Answer {
            id: "A1".into(),
            requirement_id: "R1".into(),
            text: "old".into(),
            evidence_ids: vec![],
        };
        let mut events = Events::default();
        let revision = reopen_and_emit(&answer, "new", &mut events).unwrap();
        assert_eq!(revision.previous_text, "old");
        assert_eq!(events.0.len(), 1);
    }
}
