//! Typed Apache ECharts graph projection.
use contract_model::Impact;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
/// Graph node.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct Node {
    /// Node id.
    pub id: String,
    /// User-visible label.
    pub name: String,
    /// Change or requirement.
    pub category: u8,
}
/// Graph edge.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct Edge {
    /// Source id.
    pub source: String,
    /// Target id.
    pub target: String,
    /// Strength.
    pub value: f64,
}
/// ECharts graph payload.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct Graph {
    /// Nodes.
    pub nodes: Vec<Node>,
    /// Edges.
    pub links: Vec<Edge>,
}
/// Project impacts into graph data owned by Rust.
#[must_use]
pub fn project(impacts: &[Impact]) -> Graph {
    let changes: BTreeSet<_> = impacts.iter().map(|i| i.change_id.clone()).collect();
    let requirements: BTreeSet<_> = impacts.iter().map(|i| i.requirement_id.clone()).collect();
    let nodes = changes
        .into_iter()
        .map(|id| Node {
            id: id.clone(),
            name: id,
            category: 0,
        })
        .chain(requirements.into_iter().map(|id| Node {
            id: id.clone(),
            name: id,
            category: 1,
        }))
        .collect();
    let links = impacts
        .iter()
        .map(|i| Edge {
            source: i.change_id.clone(),
            target: i.requirement_id.clone(),
            value: i.strength,
        })
        .collect();
    Graph { nodes, links }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn projection_deduplicates_nodes() {
        let i = Impact {
            change_id: "C".into(),
            requirement_id: "R".into(),
            strength: 0.5,
            reasons: vec![],
        };
        assert_eq!(project(&[i.clone(), i]).nodes.len(), 2)
    }
}
