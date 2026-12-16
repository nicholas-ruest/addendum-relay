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
}
