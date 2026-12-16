//! Addendum Relay application service, composed entirely in Rust.
use agentdb_adapter::Episode;
use contract_model::{
    Analysis, Answer, Change, CoherenceLease, EvidenceFact, PriorEpisode, Provenance, Requirement,
    RevisionRecord, Workspace,
};
use fact_adapter::Fact;
use factor_route::Candidate;
use review_context::{Review, Status};
use thiserror::Error;

/// Application boundary error.
#[derive(Debug, Error)]
pub enum AppError {
    /// Workspace validation failed.
    #[error("workspace rejected: {0}")]
    Workspace(String),
    /// Analysis cannot produce a supported route.
    #[error("analysis abstained: {0}")]
    Abstained(String),
    /// Serialization failed.
    #[error(transparent)]
    Json(#[from] serde_json::Error),
}

/// Seed a useful, explicitly authored demonstration opportunity.
#[must_use]
pub fn seed_workspace() -> Workspace {
    let mut workspace = Workspace {
        version: 2,
        title: "Northline Digital Services RFP".into(),
        closes_at: "2026-12-22T19:00:00Z".into(),
        requirements: vec![
            Requirement { id: "R-01".into(), text: "Provide three client references for cloud migration work completed in the last five years".into(), review_minutes: 18, failure_probability: 0.34, provenance: Provenance::Observed },
            Requirement { id: "R-02".into(), text: "Submit the accessibility conformance plan and named testing lead".into(), review_minutes: 24, failure_probability: 0.42, provenance: Provenance::Observed },
            Requirement { id: "R-03".into(), text: "Confirm pricing remains valid for one hundred and twenty days after closing".into(), review_minutes: 12, failure_probability: 0.31, provenance: Provenance::Observed },
            Requirement { id: "R-04".into(), text: "Describe incident response coverage and the four hour notification commitment".into(), review_minutes: 16, failure_probability: 0.27, provenance: Provenance::Observed },
            Requirement { id: "R-05".into(), text: "Upload the signed submission before the stated closing deadline".into(), review_minutes: 8, failure_probability: 0.49, provenance: Provenance::Observed },
        ],
        answers: vec![
            Answer { id: "A-01".into(), requirement_id: "R-01".into(), text: "Three references are attached with contact permission.".into(), evidence_ids: vec!["base-rfp".into()] },
            Answer { id: "A-02".into(), requirement_id: "R-02".into(), text: "Our WCAG testing plan identifies the responsible lead.".into(), evidence_ids: vec!["base-rfp".into()] },
            Answer { id: "A-03".into(), requirement_id: "R-03".into(), text: "Pricing is held for ninety days.".into(), evidence_ids: vec!["base-rfp".into()] },
            Answer { id: "A-04".into(), requirement_id: "R-04".into(), text: "Critical incidents are reported within eight hours.".into(), evidence_ids: vec!["base-rfp".into()] },
            Answer { id: "A-05".into(), requirement_id: "R-05".into(), text: "Submission is scheduled for December 21.".into(), evidence_ids: vec!["base-rfp".into()] },
        ],
        changes: vec![
            Change { id: "C-01".into(), text: "The closing deadline moves to December 20 at 14:00 Eastern.".into(), source: "Addendum 03".into(), observed_at: "2026-12-15T15:10:00Z".into() },
            Change { id: "C-02".into(), text: "Pricing must remain valid for one hundred and twenty days after closing.".into(), source: "Addendum 03".into(), observed_at: "2026-12-15T15:10:00Z".into() },
            Change { id: "C-03".into(), text: "The incident notification commitment is reduced to four hours.".into(), source: "Clarification 11".into(), observed_at: "2026-12-15T16:40:00Z".into() },
        ],
        revisions: Vec::new(),
        completed_requirement_ids: Vec::new(),
        coherence: CoherenceLease { source_hash: String::new(), epoch: 1, requirement_ids: Vec::new() },
        evidence_facts: vec![EvidenceFact { id: "solicitation:title".into(), partition: "frozen".into(), value: "Northline Digital Services RFP".into() }],
        prior_episodes: vec![
            PriorEpisode { id: "deadline-family".into(), tags: vec!["deadline".into(), "closing".into()], missed: true },
            PriorEpisode { id: "pricing-family".into(), tags: vec!["pricing".into(), "valid".into()], missed: true },
        ],
        receipt: None,
    };
    refresh_integrations(&mut workspace, 1);
    workspace
}

fn source_hash(workspace: &Workspace) -> String {
    text_fingerprint::fingerprint(
        &workspace
            .changes
            .iter()
            .map(|change| change.text.as_str())
            .collect::<Vec<_>>()
            .join("\n"),
    )
}

fn refresh_integrations(workspace: &mut Workspace, epoch: u64) {
    let impacts = impact_context::connect(&workspace.changes, &workspace.requirements);
    workspace.coherence = CoherenceLease {
        source_hash: source_hash(workspace),
        epoch,
        requirement_ids: impacts
            .iter()
            .map(|impact| impact.requirement_id.clone())
            .collect::<std::collections::BTreeSet<_>>()
            .into_iter()
            .collect(),
    };
    workspace
        .evidence_facts
        .retain(|fact| fact.partition == "frozen");
    workspace
        .evidence_facts
        .extend(workspace.changes.iter().map(|change| EvidenceFact {
            id: format!("change:{}", change.id),
            partition: "live".into(),
            value: change.text.clone(),
        }));
    workspace.completed_requirement_ids.clear();
}

#[derive(serde::Deserialize)]
struct SealedCalibrationFixture {
    factor_first_zero_loss_depth: usize,
}

fn calibration_cases() -> Vec<factor_route::CalibrationCase> {
    let fixtures: Vec<SealedCalibrationFixture> =
        serde_json::from_str(include_str!("../../../evidence/calibration-fixtures.json"))
            .expect("sealed calibration fixture JSON is release-validated");
    fixtures
        .into_iter()
        .map(|fixture| factor_route::CalibrationCase {
            candidates: vec![
                Candidate {
                    id: "lexical-impact".into(),
                    minutes: 8,
                    failure_margin: 0.14,
                    theta: 2.4,
                },
                Candidate {
                    id: "constraint-scan".into(),
                    minutes: 20,
                    failure_margin: 0.23,
                    theta: 5.0,
                },
                Candidate {
                    id: "evidence-age".into(),
                    minutes: 7,
                    failure_margin: 0.31,
                    theta: 0.5,
                },
                Candidate {
                    id: "prior-miss".into(),
                    minutes: 12,
                    failure_margin: 0.38,
                    theta: 1.3,
                },
            ],
            first_success_depth: fixture.factor_first_zero_loss_depth,
        })
        .collect()
}

/// Analyze an accepted workspace and return a review route.
pub fn analyze(workspace: &Workspace) -> Result<Analysis, AppError> {
    portfolio_context::validate(workspace).map_err(|e| AppError::Workspace(e.to_string()))?;
    opportunity_context::define("active", &workspace.title, &workspace.closes_at)
        .map_err(|e| AppError::Workspace(e.to_string()))?;
    addendum_context::validate(&workspace.changes)
        .map_err(|e| AppError::Workspace(e.to_string()))?;
    let impacts = impact_context::connect(&workspace.changes, &workspace.requirements);
    if impacts.is_empty() {
        return Err(AppError::Abstained(
            "no explainable change-to-requirement edge".into(),
        ));
    }
    let source_hash = source_hash(workspace);
    let lease = rulake_adapter::Lease {
        source_hash: workspace.coherence.source_hash.clone(),
        epoch: workspace.coherence.epoch,
        requirement_ids: workspace.coherence.requirement_ids.clone(),
    };
    let current_ids = impacts
        .iter()
        .map(|impact| impact.requirement_id.clone())
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .collect::<Vec<_>>();
    let mut lease_book = rulake_adapter::LeaseBook::new();
    lease_book
        .append(lease)
        .map_err(|e| AppError::Abstained(e.to_string()))?;
    let cached_version = lease_book
        .resolve(&source_hash, workspace.coherence.epoch, &current_ids)
        .map_err(|e| AppError::Abstained(e.to_string()))?;
    let current_ids = impacts
        .iter()
        .map(|impact| impact.requirement_id.as_str())
        .collect::<std::collections::BTreeSet<_>>();
    let cached_ids = cached_version
        .lease
        .requirement_ids
        .iter()
        .map(String::as_str)
        .collect::<std::collections::BTreeSet<_>>();
    if current_ids != cached_ids {
        return Err(AppError::Abstained(
            "RuLake coherence lease does not cover the current impact set".into(),
        ));
    }
    for change in &workspace.changes {
        evidence_context::ingest(&change.id, "live", &change.text)
            .map_err(|e| AppError::Workspace(e.to_string()))?;
    }
    let mut fact_store = fact_adapter::FactStore::new();
    for evidence in &workspace.evidence_facts {
        fact_store
            .insert(Fact {
                id: evidence.id.clone(),
                partition: evidence.partition.clone(),
                value: evidence.value.clone(),
            })
            .map_err(|e| AppError::Workspace(e.to_string()))?;
    }
    if fact_store
        .resolve("solicitation:title")
        .is_none_or(|fact| fact.partition != "frozen")
    {
        return Err(AppError::Workspace(
            "FACT frozen solicitation projection is missing".into(),
        ));
    }
    let episodes = workspace
        .prior_episodes
        .iter()
        .map(|episode| Episode {
            id: episode.id.clone(),
            tags: episode.tags.clone(),
            missed: episode.missed,
        })
        .collect::<Vec<_>>();
    let remaining_ids = impacts
        .iter()
        .map(|impact| impact.requirement_id.clone())
        .filter(|id| !workspace.completed_requirement_ids.contains(id))
        .collect::<std::collections::BTreeSet<_>>();
    if remaining_ids.is_empty() {
        let receipt = receipt_context::mint(&(workspace, &impacts, "complete"))?;
        return Ok(Analysis {
            impacts,
            actions: Vec::new(),
            independent_risk: 0.0,
            calibrated_risk: 0.0,
            selected_minutes: 0,
            receipt,
            notices: vec![
                "Current accepted change epoch has no remaining routed review actions.".into(),
            ],
        });
    }
    let strategy_candidates = vec![
        Candidate {
            id: "lexical-impact".into(),
            minutes: 8,
            failure_margin: 0.14,
            theta: 2.4,
        },
        Candidate {
            id: "constraint-scan".into(),
            minutes: 20,
            failure_margin: 0.23,
            theta: 5.0,
        },
        Candidate {
            id: "evidence-age".into(),
            minutes: 7,
            failure_margin: 0.31,
            theta: 0.5,
        },
        Candidate {
            id: "prior-miss".into(),
            minutes: 12,
            failure_margin: 0.38,
            theta: 1.3,
        },
    ];
    let calibrated_weight = factor_route::calibrate_cases(&calibration_cases(), 0.2)
        .map_err(|e| AppError::Abstained(e.to_string()))?;
    let strategy_route = factor_route::route(&strategy_candidates, calibrated_weight)
        .map_err(|e| AppError::Abstained(e.to_string()))?;
    if !strategy_route.supported {
        return Err(AppError::Abstained(
            "calibrated strategy bundle was not issued".into(),
        ));
    }
    let selected_strategies = strategy_route
        .actions
        .iter()
        .filter(|action| action.selected)
        .map(|action| action.requirement_id.as_str())
        .collect::<std::collections::BTreeSet<_>>();
    let mut actions = Vec::new();
    for req in workspace
        .requirements
        .iter()
        .filter(|requirement| remaining_ids.contains(&requirement.id))
    {
        let strongest = impacts
            .iter()
            .filter(|i| i.requirement_id == req.id)
            .map(|i| i.strength)
            .fold(0.0, f64::max);
        let tags = req
            .text
            .split_whitespace()
            .map(|v| v.to_lowercase())
            .collect::<Vec<_>>();
        let prior = agentdb_adapter::rank(
            &episodes,
            &tags,
            agentdb_adapter::RetrievalPolicy::default(),
        )
        .map_err(|error| AppError::Workspace(error.to_string()))?
        .into_iter()
        .next()
        .map_or(0.0, |ranked| {
            if ranked.episode.missed {
                ranked.score * 0.08
            } else {
                0.0
            }
        });
        let constraint_match = tags.iter().any(|tag| {
            matches!(
                tag.trim_matches(|character: char| !character.is_alphanumeric()),
                "deadline" | "closing" | "pricing" | "incident" | "notification"
            )
        });
        let evidence_match = workspace
            .answers
            .iter()
            .find(|answer| answer.requirement_id == req.id)
            .is_some_and(|answer| answer.evidence_ids.iter().any(|id| id == "base-rfp"));
        let selected = (selected_strategies.contains("lexical-impact") && strongest >= 0.25)
            || (selected_strategies.contains("constraint-scan") && constraint_match)
            || (selected_strategies.contains("evidence-age") && evidence_match)
            || (selected_strategies.contains("prior-miss") && prior > 0.0);
        actions.push(contract_model::ReviewAction {
            requirement_id: req.id.clone(),
            minutes: req.review_minutes,
            marginal_risk: (req.failure_probability * 0.10 + strongest * 0.75 + prior)
                .clamp(0.02, 0.98),
            selected,
        });
    }
    actions.sort_by(|a, b| {
        b.selected
            .cmp(&a.selected)
            .then_with(|| {
                (b.marginal_risk / f64::from(b.minutes))
                    .total_cmp(&(a.marginal_risk / f64::from(a.minutes)))
            })
            .then_with(|| a.requirement_id.cmp(&b.requirement_id))
    });
    let selected_minutes = actions
        .iter()
        .filter(|action| action.selected)
        .map(|action| action.minutes)
        .sum();
    let baseline = factor_route::independent_joint_failure(&strategy_candidates);
    let receipt = receipt_context::mint(&(workspace, &impacts, &actions, &strategy_route.actions))?;
    let strategy_summary = selected_strategies
        .iter()
        .copied()
        .collect::<Vec<_>>()
        .join(", ");
    Ok(Analysis { impacts, actions, independent_risk: baseline, calibrated_risk: strategy_route.residual_risk, selected_minutes, receipt, notices: vec!["Synthetic mechanism estimate; not procurement, legal, completeness, or success assurance.".into(), format!("Selected redundant detectors: {strategy_summary}. FactorRoute-F maps their union back to answers; preregistered Clayton links are not the paper's fitted model or guarantees.")] })
}

/// Validate browser-side Readability output and turn each substantive line into a change.
pub fn accept_extracted(
    text: &str,
    source: &str,
    observed_at: &str,
) -> Result<Vec<Change>, AppError> {
    let accepted = html_boundary::accept_readability_text(text)
        .map_err(|e| AppError::Workspace(e.to_string()))?;
    let changes = accepted
        .lines()
        .map(str::trim)
        .filter(|line| line.len() >= 12)
        .take(40)
        .enumerate()
        .map(|(index, text)| Change {
            id: format!("imported-{:02}", index + 1),
            text: text.to_owned(),
            source: source.to_owned(),
            observed_at: observed_at.to_owned(),
        })
        .collect::<Vec<_>>();
    addendum_context::validate(&changes).map_err(|e| AppError::Workspace(e.to_string()))?;
    Ok(changes)
}

/// Atomically replace the accepted change corpus, refresh all integration
/// boundaries, and prove the next state is analyzable before returning it.
pub fn accept_import(
    workspace: &Workspace,
    text: &str,
    source: &str,
    observed_at: &str,
) -> Result<Workspace, AppError> {
    let changes = accept_extracted(text, source, observed_at)?;
    let mut next = workspace.clone();
    next.changes = changes;
    let epoch = workspace
        .coherence
        .epoch
        .checked_add(1)
        .ok_or_else(|| AppError::Workspace("coherence epoch overflow".into()))?;
    refresh_integrations(&mut next, epoch);
    analyze(&next)?;
    Ok(next)
}

/// Reopen one answer while preserving its accepted predecessor.
pub fn revise(workspace: &Workspace, answer_id: &str, text: &str) -> Result<Workspace, AppError> {
    let mut next = workspace.clone();
    let answer = next
        .answers
        .iter_mut()
        .find(|answer| answer.id == answer_id)
        .ok_or_else(|| AppError::Workspace("answer id not found".into()))?;
    let revision =
        answer_context::reopen(answer, text).map_err(|e| AppError::Workspace(e.to_string()))?;
    *answer = revision.current;
    lexical_contract::validate(&[lexical_contract::Block {
        id: answer_id.into(),
        text: text.into(),
    }])
    .map_err(|e| AppError::Workspace(e.to_string()))?;
    let requirement_id = answer.requirement_id.clone();
    let previous_text = revision.previous_text;
    let receipt = receipt_context::mint(&(answer_id, &previous_text, text))?;
    let review = complete_review(&requirement_id, &receipt)?;
    next.revisions.push(RevisionRecord {
        answer_id: answer_id.into(),
        requirement_id: requirement_id.clone(),
        previous_text,
        accepted_text: text.into(),
        receipt: receipt.clone(),
    });
    if review.status == Status::Reviewed
        && !next.completed_requirement_ids.contains(&requirement_id)
    {
        next.completed_requirement_ids.push(requirement_id);
    }
    next.receipt = Some(receipt);
    analyze(&next)?;
    Ok(next)
}

/// Complete a review and return its receipt-bearing state.
pub fn complete_review(requirement_id: &str, receipt: &str) -> Result<Review, AppError> {
    let mut review = Review {
        requirement_id: requirement_id.into(),
        status: Status::Open,
        receipt: None,
    };
    review_context::complete(&mut review, receipt)
        .map_err(|e| AppError::Workspace(e.to_string()))?;
    Ok(review)
}

/// Render the Rust-owned graph contract.
#[must_use]
pub fn graph(analysis: &Analysis) -> echarts_contract::Graph {
    echarts_contract::project(&analysis.impacts)
}

/// Validate snapshot JSON before returning it.
pub fn import_snapshot(text: &str) -> Result<Workspace, AppError> {
    let workspace =
        snapshot_context::import(text).map_err(|e| AppError::Workspace(e.to_string()))?;
    analyze(&workspace)?;
    Ok(workspace)
}

/// Export accepted state deterministically.
pub fn export_snapshot(workspace: &Workspace) -> Result<String, AppError> {
    snapshot_context::export(workspace).map_err(|e| AppError::Workspace(e.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn seed_route_is_supported_and_receipted() {
        let result = analyze(&seed_workspace()).unwrap();
        assert!(!result.receipt.is_empty());
        assert!(result.actions.iter().any(|a| a.selected));
    }
    #[test]
    fn invalid_snapshot_does_not_produce_state() {
        assert!(import_snapshot("{}").is_err());
    }
    #[test]
    fn revision_retains_workspace_and_changes_receipt() {
        let seed = seed_workspace();
        let edited = revise(&seed, "A-03", "Pricing is valid for 120 days.").unwrap();
        assert_eq!(edited.answers[2].text, "Pricing is valid for 120 days.");
        assert_eq!(
            edited.revisions[0].previous_text,
            "Pricing is held for ninety days."
        );
        assert!(edited.completed_requirement_ids.contains(&"R-03".into()));
        assert!(
            !analyze(&edited)
                .unwrap()
                .actions
                .iter()
                .any(|action| action.selected && action.requirement_id == "R-03")
        );
        assert!(edited.receipt.is_some());
    }
    #[test]
    fn stale_rulake_lease_rejects_production_analysis() {
        let mut seed = seed_workspace();
        seed.coherence.source_hash = "stale".into();
        assert!(matches!(analyze(&seed), Err(AppError::Abstained(_))));
    }
    #[test]
    fn removing_rulake_projection_rejects_production_analysis() {
        let mut seed = seed_workspace();
        seed.coherence.requirement_ids.clear();
        assert!(matches!(analyze(&seed), Err(AppError::Abstained(_))));
    }
    #[test]
    fn fact_collision_rejects_live_overwrite_of_frozen_evidence() {
        let mut seed = seed_workspace();
        seed.evidence_facts.push(EvidenceFact {
            id: "solicitation:title".into(),
            partition: "live".into(),
            value: "replacement".into(),
        });
        assert!(matches!(analyze(&seed), Err(AppError::Workspace(_))));
    }
    #[test]
    fn removing_fact_frozen_root_rejects_production_analysis() {
        let mut seed = seed_workspace();
        seed.evidence_facts
            .retain(|fact| fact.id != "solicitation:title");
        assert!(matches!(analyze(&seed), Err(AppError::Workspace(_))));
    }
    #[test]
    fn snapshot_roundtrip_preserves_revision_history_and_completion() {
        let edited = revise(&seed_workspace(), "A-03", "Pricing is valid for 120 days.").unwrap();
        let restored = import_snapshot(&export_snapshot(&edited).unwrap()).unwrap();
        assert_eq!(restored.revisions, edited.revisions);
        assert_eq!(
            restored.completed_requirement_ids,
            edited.completed_requirement_ids
        );
        assert_eq!(restored.receipt, edited.receipt);
    }
    #[test]
    fn accepted_import_refreshes_coherence_facts_and_review_epoch() {
        let reviewed = revise(&seed_workspace(), "A-03", "Pricing is valid for 120 days.").unwrap();
        let prior_epoch = reviewed.coherence.epoch;
        assert!(!reviewed.completed_requirement_ids.is_empty());
        let next = accept_import(
            &reviewed,
            "Pricing must remain valid for one hundred and twenty days after closing.\nThe closing deadline moves to December 20 at 14:00 Eastern.",
            "Addendum 04.html",
            "2026-12-16T01:00:00Z",
        ).unwrap();
        assert_eq!(next.coherence.epoch, prior_epoch + 1);
        assert!(next.completed_requirement_ids.is_empty());
        assert!(
            next.evidence_facts
                .iter()
                .any(|fact| fact.partition == "live" && fact.id == "change:imported-01")
        );
        assert!(analyze(&next).is_ok());
    }
    #[test]
    fn agentdb_outcome_confidence_changes_the_production_risk_score() {
        let with_prior = seed_workspace();
        let with_score = analyze(&with_prior)
            .unwrap()
            .actions
            .iter()
            .find(|action| action.requirement_id == "R-03")
            .unwrap()
            .marginal_risk;
        let mut lower_confidence = with_prior;
        lower_confidence
            .prior_episodes
            .iter_mut()
            .for_each(|episode| episode.missed = false);
        let lower_score = analyze(&lower_confidence)
            .unwrap()
            .actions
            .iter()
            .find(|action| action.requirement_id == "R-03")
            .unwrap()
            .marginal_risk;
        assert!(with_score > lower_score);
    }
    #[test]
    fn removing_agentdb_index_changes_production_risk_score() {
        let mut seed = seed_workspace();
        let with_score = analyze(&seed)
            .unwrap()
            .actions
            .iter()
            .find(|action| action.requirement_id == "R-03")
            .unwrap()
            .marginal_risk;
        seed.prior_episodes.clear();
        let without_score = analyze(&seed)
            .unwrap()
            .actions
            .iter()
            .find(|action| action.requirement_id == "R-03")
            .unwrap()
            .marginal_risk;
        assert!(with_score > without_score);
    }
}
