//! Shared, versioned product contracts.

use serde::{Deserialize, Serialize};

/// Provenance class carried by every imported fact.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Provenance {
    /// Extracted directly from supplied source material.
    Observed,
    /// Written by the user or shipped demonstration.
    Authored,
    /// Derived by a deterministic rule.
    Inferred,
    /// Estimated by the frontier mechanism.
    Predicted,
}

/// A tender requirement.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct Requirement {
    /// Stable identifier.
    pub id: String,
    /// Requirement text.
    pub text: String,
    /// Cost of reviewing the linked answer, in minutes.
    pub review_minutes: u32,
    /// Declared failure probability before review.
    pub failure_probability: f64,
    /// Provenance class.
    pub provenance: Provenance,
}

/// A draft answer linked to one requirement.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct Answer {
    /// Stable identifier.
    pub id: String,
    /// Requirement identifier.
    pub requirement_id: String,
    /// Editable draft.
    pub text: String,
    /// Current evidence identifiers.
    pub evidence_ids: Vec<String>,
}

/// Immutable predecessor retained whenever an answer is accepted again.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct RevisionRecord {
    /// Answer identity.
    pub answer_id: String,
    /// Requirement identity.
    pub requirement_id: String,
    /// Previously accepted text.
    pub previous_text: String,
    /// Newly accepted text.
    pub accepted_text: String,
    /// Receipt covering the transition.
    pub receipt: String,
}

/// Persisted coherence boundary derived from RuLake's lease discipline.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct CoherenceLease {
    /// Hash of the accepted change corpus.
    pub source_hash: String,
    /// Monotonic accepted-source epoch.
    pub epoch: u64,
    /// Requirement identities cached for this source.
    pub requirement_ids: Vec<String>,
}

/// Frozen or live evidence record validated through the FACT adapter.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct EvidenceFact {
    /// Stable evidence identity.
    pub id: String,
    /// Either `frozen` or `live`.
    pub partition: String,
    /// Evidence value.
    pub value: String,
}

/// Prior review outcome queried through the AgentDB adapter.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct PriorEpisode {
    /// Stable episode identity.
    pub id: String,
    /// Normalized retrieval tags.
    pub tags: Vec<String>,
    /// Whether the prior review missed an impact.
    pub missed: bool,
}

/// A bounded change extracted from an addendum.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct Change {
    /// Stable identifier.
    pub id: String,
    /// Plain-language change statement.
    pub text: String,
    /// Source identity.
    pub source: String,
    /// Source timestamp supplied by the user.
    pub observed_at: String,
}

/// A directed impact edge with a visible explanation.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct Impact {
    /// Change identifier.
    pub change_id: String,
    /// Requirement identifier.
    pub requirement_id: String,
    /// Normalized deterministic similarity.
    pub strength: f64,
    /// Matching terms that explain the edge.
    pub reasons: Vec<String>,
}

/// One recommended review action.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct ReviewAction {
    /// Requirement identifier.
    pub requirement_id: String,
    /// Estimated review minutes.
    pub minutes: u32,
    /// Marginal estimated risk before review.
    pub marginal_risk: f64,
    /// Whether the action is required by the selected route.
    pub selected: bool,
}

/// Serializable accepted application state.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct Workspace {
    /// Contract version.
    pub version: u32,
    /// Opportunity title.
    pub title: String,
    /// User-declared closing instant.
    pub closes_at: String,
    /// Requirements.
    pub requirements: Vec<Requirement>,
    /// Answers.
    pub answers: Vec<Answer>,
    /// Accepted changes.
    pub changes: Vec<Change>,
    /// Immutable accepted-answer history.
    pub revisions: Vec<RevisionRecord>,
    /// Requirement ids completed against the current change epoch.
    pub completed_requirement_ids: Vec<String>,
    /// Persisted RuLake-style coherence lease.
    pub coherence: CoherenceLease,
    /// FACT-style frozen and live evidence partitions.
    pub evidence_facts: Vec<EvidenceFact>,
    /// AgentDB-style advisory review episodes.
    pub prior_episodes: Vec<PriorEpisode>,
    /// Last accepted receipt.
    pub receipt: Option<String>,
}

/// Complete analysis returned to the presentation layer.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct Analysis {
    /// Impact graph edges.
    pub impacts: Vec<Impact>,
    /// Ordered review actions.
    pub actions: Vec<ReviewAction>,
    /// Baseline estimated all-miss probability.
    pub independent_risk: f64,
    /// Correlation-aware calibrated risk.
    pub calibrated_risk: f64,
    /// Total minutes in the route.
    pub selected_minutes: u32,
    /// Deterministic receipt.
    pub receipt: String,
    /// Plain-language limitations.
    pub notices: Vec<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn provenance_serializes_as_declared() {
        assert_eq!(
            serde_json::to_string(&Provenance::Observed).unwrap(),
            "\"observed\""
        );
    }
}
