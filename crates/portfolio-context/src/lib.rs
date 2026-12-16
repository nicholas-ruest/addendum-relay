//! Workspace-wide consistency boundary.
use contract_model::Workspace;
use std::collections::HashSet;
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
    if workspace
        .answers
        .iter()
        .any(|a| !ids.contains(a.requirement_id.as_str()))
    {
        return Err(PortfolioError::DanglingAnswer);
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn empty_title_fails_before_state_replace() {
        let w = Workspace {
            version: 2,
            title: String::new(),
            closes_at: "2026-12-20T12:00:00Z".into(),
            requirements: vec![],
            answers: vec![],
            changes: vec![],
            revisions: vec![],
            completed_requirement_ids: vec![],
            coherence: contract_model::CoherenceLease {
                source_hash: String::new(),
                epoch: 0,
                requirement_ids: vec![],
            },
            evidence_facts: vec![],
            prior_episodes: vec![],
            receipt: None,
        };
        assert!(matches!(validate(&w), Err(PortfolioError::Bounds)))
    }
}
