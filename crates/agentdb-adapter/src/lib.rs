//! Bounded episodic prior retrieval derived from ruvnet/agentdb.
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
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
/// Retrieve the best advisory episode with deterministic Jaccard score.
#[must_use]
pub fn retrieve<'a>(episodes: &'a [Episode], tags: &[String]) -> Option<(&'a Episode, f64)> {
    let query: BTreeSet<_> = tags.iter().collect();
    episodes
        .iter()
        .map(|e| {
            let candidate: BTreeSet<_> = e.tags.iter().collect();
            let union = query.union(&candidate).count().max(1);
            let score = query.intersection(&candidate).count() as f64 / union as f64;
            (e, score)
        })
        .filter(|(_, s)| *s > 0.0)
        .max_by(|(a, sa), (b, sb)| sa.total_cmp(sb).then_with(|| b.id.cmp(&a.id)))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn retrieval_is_advisory_and_ranked() {
        let e = Episode {
            id: "E".into(),
            tags: vec!["deadline".into()],
            missed: true,
        };
        assert_eq!(retrieve(&[e], &["deadline".into()]).unwrap().1, 1.0)
    }
}
