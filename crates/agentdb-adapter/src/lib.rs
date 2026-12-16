//! Bounded hybrid episodic-retrieval bridge derived from ruvnet/AgentDB.
//!
//! AgentDB's vector store is replaced at the WASM boundary by deterministic
//! lexical, inverse-frequency, recency, and outcome-confidence components.
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use thiserror::Error;

/// Prior review outcome.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct Episode {
    /// Stable id.
    pub id: String,
    /// Retrieval tags.
    pub tags: Vec<String>,
    /// Whether a relevant impact was missed.
    pub missed: bool,
}

/// Bounded hybrid-retrieval policy.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RetrievalPolicy {
    /// Weight of set-overlap similarity.
    pub lexical_weight: f64,
    /// Weight of inverse-document-frequency overlap.
    pub idf_weight: f64,
    /// Weight of append-order recency decay.
    pub recency_weight: f64,
    /// Minimum issued score.
    pub min_score: f64,
    /// Episode half-life measured in append positions.
    pub half_life: f64,
}

impl Default for RetrievalPolicy {
    fn default() -> Self {
        Self {
            lexical_weight: 0.35,
            idf_weight: 0.45,
            recency_weight: 0.20,
            min_score: 0.05,
            half_life: 8.0,
        }
    }
}

/// Explainable retrieval result returned to the application boundary.
#[derive(Clone, Debug, PartialEq)]
pub struct RankedEpisode<'a> {
    /// Selected episode.
    pub episode: &'a Episode,
    /// Final confidence-adjusted score.
    pub score: f64,
    /// Jaccard overlap component.
    pub lexical_score: f64,
    /// Normalized IDF overlap component.
    pub idf_score: f64,
    /// Recency decay component.
    pub recency_score: f64,
    /// Outcome confidence applied to the hybrid score.
    pub outcome_confidence: f64,
}

/// Retrieval index rejection.
#[derive(Debug, Error, Eq, PartialEq)]
pub enum RetrievalError {
    /// Episodes, tags, or policy are outside supported bounds.
    #[error("episodic retrieval input is malformed or unsupported")]
    Invalid,
    /// Episode ids must be unique.
    #[error("episodic retrieval contains duplicate episode ids")]
    Duplicate,
}

/// Rank advisory episodes with deterministic hybrid scoring.
pub fn rank<'a>(
    episodes: &'a [Episode],
    tags: &[String],
    policy: RetrievalPolicy,
) -> Result<Vec<RankedEpisode<'a>>, RetrievalError> {
    validate(episodes, tags, policy)?;
    let query = normalized_set(tags);
    let document_frequency = document_frequency(episodes);
    let query_idf = query
        .iter()
        .map(|tag| {
            idf(
                document_frequency.get(tag).copied().unwrap_or(0),
                episodes.len(),
            )
        })
        .sum::<f64>()
        .max(f64::EPSILON);
    let newest = episodes.len().saturating_sub(1) as f64;
    let mut ranked = episodes
        .iter()
        .enumerate()
        .filter_map(|(index, episode)| {
            let candidate = normalized_set(&episode.tags);
            let intersection = query.intersection(&candidate).collect::<Vec<_>>();
            if intersection.is_empty() {
                return None;
            }
            let union = query.union(&candidate).count().max(1);
            let lexical_score = intersection.len() as f64 / union as f64;
            let idf_score = (intersection
                .iter()
                .map(|tag| {
                    idf(
                        document_frequency.get(*tag).copied().unwrap_or(0),
                        episodes.len(),
                    )
                })
                .sum::<f64>()
                / query_idf)
                .clamp(0.0, 1.0);
            let age = newest - index as f64;
            let recency_score = 0.5_f64.powf(age / policy.half_life);
            let outcome_confidence = if episode.missed { 1.0 } else { 0.35 };
            let score = ((policy.lexical_weight * lexical_score)
                + (policy.idf_weight * idf_score)
                + (policy.recency_weight * recency_score))
                * outcome_confidence;
            (score >= policy.min_score).then_some(RankedEpisode {
                episode,
                score,
                lexical_score,
                idf_score,
                recency_score,
                outcome_confidence,
            })
        })
        .collect::<Vec<_>>();
    ranked.sort_by(|a, b| {
        b.score
            .total_cmp(&a.score)
            .then_with(|| a.episode.id.cmp(&b.episode.id))
    });
    Ok(ranked)
}

/// Compatibility boundary returning only the best advisory episode and score.
#[must_use]
pub fn retrieve<'a>(episodes: &'a [Episode], tags: &[String]) -> Option<(&'a Episode, f64)> {
    rank(episodes, tags, RetrievalPolicy::default())
        .ok()?
        .into_iter()
        .next()
        .map(|ranked| (ranked.episode, ranked.score))
}

fn validate(
    episodes: &[Episode],
    tags: &[String],
    policy: RetrievalPolicy,
) -> Result<(), RetrievalError> {
    if episodes.len() > 10_000
        || tags.is_empty()
        || tags.len() > 256
        || tags
            .iter()
            .any(|tag| tag.trim().is_empty() || tag.len() > 128)
        || !policy.lexical_weight.is_finite()
        || !policy.idf_weight.is_finite()
        || !policy.recency_weight.is_finite()
        || !policy.min_score.is_finite()
        || !policy.half_life.is_finite()
        || policy.lexical_weight < 0.0
        || policy.idf_weight < 0.0
        || policy.recency_weight < 0.0
        || policy.lexical_weight + policy.idf_weight + policy.recency_weight <= 0.0
        || !(0.0..=1.0).contains(&policy.min_score)
        || policy.half_life <= 0.0
        || episodes.iter().any(|episode| {
            episode.id.trim().is_empty()
                || episode.id.len() > 128
                || episode.tags.is_empty()
                || episode.tags.len() > 256
                || episode
                    .tags
                    .iter()
                    .any(|tag| tag.trim().is_empty() || tag.len() > 128)
        })
    {
        return Err(RetrievalError::Invalid);
    }
    let ids = episodes
        .iter()
        .map(|episode| episode.id.as_str())
        .collect::<BTreeSet<_>>();
    if ids.len() != episodes.len() {
        return Err(RetrievalError::Duplicate);
    }
    Ok(())
}

fn normalized_set(tags: &[String]) -> BTreeSet<String> {
    tags.iter()
        .map(|tag| {
            tag.trim_matches(|character: char| !character.is_alphanumeric())
                .to_lowercase()
        })
        .filter(|tag| !tag.is_empty())
        .collect()
}

fn document_frequency(episodes: &[Episode]) -> BTreeMap<String, usize> {
    let mut counts = BTreeMap::new();
    for episode in episodes {
        for tag in normalized_set(&episode.tags) {
            *counts.entry(tag).or_insert(0) += 1;
        }
    }
    counts
}

fn idf(document_frequency: usize, document_count: usize) -> f64 {
    (((document_count + 1) as f64 / (document_frequency + 1) as f64).ln() + 1.0).max(0.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn episode(id: &str, tags: &[&str], missed: bool) -> Episode {
        Episode {
            id: id.into(),
            tags: tags.iter().map(|tag| (*tag).into()).collect(),
            missed,
        }
    }

    #[test]
    fn hybrid_retrieval_explains_and_ranks_prior_misses() {
        let episodes = vec![
            episode("old-hit", &["deadline", "closing"], false),
            episode("new-miss", &["deadline", "closing"], true),
        ];
        let ranked = rank(
            &episodes,
            &["Deadline".into(), "closing,".into()],
            RetrievalPolicy::default(),
        )
        .unwrap();
        assert_eq!(ranked[0].episode.id, "new-miss");
        assert_eq!(ranked[0].lexical_score, 1.0);
        assert!(ranked[0].outcome_confidence > ranked[1].outcome_confidence);
    }

    #[test]
    fn rare_overlap_receives_more_idf_weight() {
        let episodes = vec![
            episode("common", &["deadline"], true),
            episode("rare", &["pricing"], true),
            episode("other", &["deadline"], true),
        ];
        let ranked = rank(
            &episodes,
            &["deadline".into(), "pricing".into()],
            RetrievalPolicy::default(),
        )
        .unwrap();
        let rare = ranked
            .iter()
            .find(|item| item.episode.id == "rare")
            .unwrap();
        let common = ranked
            .iter()
            .find(|item| item.episode.id == "common")
            .unwrap();
        assert!(rare.idf_score > common.idf_score);
    }

    #[test]
    fn duplicate_episode_ids_fail_closed() {
        let episodes = vec![
            episode("same", &["deadline"], true),
            episode("same", &["pricing"], false),
        ];
        assert_eq!(
            rank(&episodes, &["deadline".into()], RetrievalPolicy::default()),
            Err(RetrievalError::Duplicate)
        );
    }

    #[test]
    fn no_overlap_issues_no_advisory_result() {
        let episodes = vec![episode("pricing", &["pricing"], true)];
        assert!(retrieve(&episodes, &["deadline".into()]).is_none());
        assert!(retrieve(&[], &["deadline".into()]).is_none());
    }

    #[test]
    fn pinned_upstream_contract_fixture_is_attributable() {
        let fixture = include_str!("../fixtures/bridge-contract.json");
        assert!(fixture.contains("84081e21afa383f7f0849fed96c90b177ce27c8b"));
        assert!(fixture.contains("src/controllers/episode-hybrid.ts"));
        assert!(fixture.contains("src/controllers/ReflexionMemory.ts"));
        assert!(fixture.contains("hybrid retrieval"));
    }
}
