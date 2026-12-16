//! Workspace-wide consistency boundary.
use contract_model::Workspace;
use std::collections::{HashMap, HashSet};
use thiserror::Error;
/// Portfolio validation error.
#[derive(Debug, Error)]
pub enum PortfolioError {
    /// Requirement set invalid.
    #[error(transparent)]
    Requirements(#[from] requirement_context::RequirementError),
    /// Answer points outside the workspace.
    #[error("answer requirement link is missing")]
    DanglingAnswer,
    /// Answer or revision identity and lineage is inconsistent.
    #[error("answer or revision lineage is inconsistent")]
    RevisionLineage,
    /// A completion is not backed by a receipt-bearing revision.
    #[error("completed requirements require a matching accepted revision")]
    ForgedCompletion,
    /// Evidence partitions or identities are invalid.
    #[error("evidence facts are invalid or ambiguous")]
    EvidenceFacts,
    /// Prior episodic records are invalid or ambiguous.
    #[error("prior episodes are invalid or ambiguous")]
    PriorEpisodes,
    /// Unsupported state version or size.
    #[error("workspace version or size is unsupported")]
    Bounds,
}
/// Validate an entire imported workspace before replacing accepted state.
pub fn validate(workspace: &Workspace) -> Result<(), PortfolioError> {
    if workspace.version != 2
        || workspace.title.trim().is_empty()
        || workspace.closes_at.len() < 10
        || workspace.requirements.len() > 500
        || workspace.answers.len() > 500
        || workspace.changes.len() > 500
        || workspace.revisions.len() > 5_000
        || workspace.evidence_facts.len() > 1_000
        || workspace.prior_episodes.len() > 1_000
    {
        return Err(PortfolioError::Bounds);
    }
    requirement_context::validate(&workspace.requirements)?;
    let ids: HashSet<_> = workspace
        .requirements
        .iter()
        .map(|r| r.id.as_str())
        .collect();
    let mut answer_ids = HashSet::new();
    let mut answers_by_id = HashMap::new();
    for answer in &workspace.answers {
        if answer.id.trim().is_empty()
            || !answer_ids.insert(answer.id.as_str())
            || !ids.contains(answer.requirement_id.as_str())
            || answer.text.trim().is_empty()
            || answer.text.len() > 50_000
            || answer.evidence_ids.len() > 500
            || answer
                .evidence_ids
                .iter()
                .any(|id| id.trim().is_empty() || id.len() > 200)
        {
            return Err(PortfolioError::DanglingAnswer);
        }
        answers_by_id.insert(answer.id.as_str(), answer);
    }
    let mut accepted_by_answer: HashMap<&str, &str> = HashMap::new();
    let mut latest_receipt_by_answer: HashMap<&str, &str> = HashMap::new();
    for revision in &workspace.revisions {
        let Some(answer) = answers_by_id.get(revision.answer_id.as_str()) else {
            return Err(PortfolioError::RevisionLineage);
        };
        let expected_receipt = receipt_context::mint(&(
            revision.answer_id.as_str(),
            revision.previous_text.as_str(),
            revision.accepted_text.as_str(),
        ))
        .map_err(|_| PortfolioError::RevisionLineage)?;
        if answer.requirement_id != revision.requirement_id
            || revision.previous_text.trim().is_empty()
            || revision.accepted_text.trim().is_empty()
            || revision.previous_text.len() > 50_000
            || revision.accepted_text.len() > 50_000
            || revision.receipt != expected_receipt
            || accepted_by_answer
                .get(revision.answer_id.as_str())
                .is_some_and(|accepted| *accepted != revision.previous_text)
        {
            return Err(PortfolioError::RevisionLineage);
        }
        accepted_by_answer.insert(revision.answer_id.as_str(), revision.accepted_text.as_str());
        latest_receipt_by_answer.insert(revision.answer_id.as_str(), revision.receipt.as_str());
    }
    if accepted_by_answer.iter().any(|(answer_id, accepted)| {
        answers_by_id
            .get(*answer_id)
            .is_none_or(|answer| answer.text.as_str() != *accepted)
    }) || workspace
        .revisions
        .last()
        .is_some_and(|revision| workspace.receipt.as_deref() != Some(revision.receipt.as_str()))
    {
        return Err(PortfolioError::RevisionLineage);
    }
    let mut completed = HashSet::new();
    if workspace.completed_requirement_ids.iter().any(|id| {
        if !ids.contains(id.as_str()) || !completed.insert(id.as_str()) {
            return true;
        }
        let mut matching_answers = workspace
            .answers
            .iter()
            .filter(|answer| answer.requirement_id == *id);
        let Some(answer) = matching_answers.next() else {
            return true;
        };
        matching_answers.next().is_some()
            || !latest_receipt_by_answer.contains_key(answer.id.as_str())
    }) {
        return Err(PortfolioError::ForgedCompletion);
    }
    let mut fact_ids = HashSet::new();
    if workspace.evidence_facts.iter().any(|fact| {
        fact.id.trim().is_empty()
            || fact.id.len() > 200
            || fact.value.trim().is_empty()
            || fact.value.len() > 200_000
            || !matches!(fact.partition.as_str(), "frozen" | "live")
            || !fact_ids.insert(fact.id.as_str())
    }) {
        return Err(PortfolioError::EvidenceFacts);
    }
    let mut episode_ids = HashSet::new();
    if workspace.prior_episodes.iter().any(|episode| {
        episode.id.trim().is_empty()
            || episode.id.len() > 128
            || !episode_ids.insert(episode.id.as_str())
            || episode.tags.is_empty()
            || episode.tags.len() > 256
            || episode
                .tags
                .iter()
                .any(|tag| tag.trim().is_empty() || tag.len() > 128)
    }) {
        return Err(PortfolioError::PriorEpisodes);
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    use contract_model::{
        Answer, CoherenceLease, EvidenceFact, PriorEpisode, Provenance, Requirement, RevisionRecord,
    };

    fn bounded_workspace() -> Workspace {
        Workspace {
            version: 2,
            title: "Bounded workspace".into(),
            closes_at: "2026-12-20T12:00:00Z".into(),
            requirements: vec![Requirement {
                id: "R-01".into(),
                text: "Provide a supported answer".into(),
                review_minutes: 10,
                failure_probability: 0.2,
                provenance: Provenance::Observed,
            }],
            answers: vec![Answer {
                id: "A-01".into(),
                requirement_id: "R-01".into(),
                text: "Current answer".into(),
                evidence_ids: vec![],
            }],
            changes: vec![],
            revisions: vec![],
            completed_requirement_ids: vec![],
            coherence: CoherenceLease {
                source_hash: String::new(),
                epoch: 0,
                requirement_ids: vec![],
            },
            evidence_facts: vec![],
            prior_episodes: vec![],
            receipt: None,
        }
    }

    #[test]
    fn empty_title_fails_before_state_replace() {
        let mut w = bounded_workspace();
        w.title.clear();
        assert!(matches!(validate(&w), Err(PortfolioError::Bounds)))
    }

    #[test]
    fn forged_revision_receipt_and_answer_text_are_rejected() {
        let mut w = bounded_workspace();
        w.revisions.push(RevisionRecord {
            answer_id: "A-01".into(),
            requirement_id: "R-01".into(),
            previous_text: "Prior answer".into(),
            accepted_text: "Current answer".into(),
            receipt: "forged".into(),
        });
        w.completed_requirement_ids.push("R-01".into());
        w.receipt = Some("forged".into());
        assert!(matches!(validate(&w), Err(PortfolioError::RevisionLineage)));
    }

    #[test]
    fn ambiguous_fact_partition_is_rejected() {
        let mut w = bounded_workspace();
        w.evidence_facts = vec![
            EvidenceFact {
                id: "same".into(),
                partition: "frozen".into(),
                value: "base".into(),
            },
            EvidenceFact {
                id: "same".into(),
                partition: "live".into(),
                value: "override".into(),
            },
        ];
        assert!(matches!(validate(&w), Err(PortfolioError::EvidenceFacts)));
    }

    #[test]
    fn oversized_prior_episode_is_rejected() {
        let mut w = bounded_workspace();
        w.prior_episodes.push(PriorEpisode {
            id: "x".repeat(129),
            tags: vec!["deadline".into()],
            missed: true,
        });
        assert!(matches!(validate(&w), Err(PortfolioError::PriorEpisodes)));
    }
}
