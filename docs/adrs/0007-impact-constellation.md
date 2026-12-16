# ADR-0007: Make the impact graph the primary visualization
Status: Accepted

## Context
Bid teams need to see why a changed sentence reopens particular answers, not scan another status table.
## Alternatives
Checklist; diff list; interactive change-to-requirement constellation.
## Decision
Project Rust-owned typed nodes and edges into Apache ECharts with reasons, weights, adjacency focus, and mobile resizing.
## Tradeoffs and consequences
Force layouts vary slightly and require canvas accessibility text. The graph makes cross-cutting changes visible at a glance.
## Validation evidence
`echarts-contract` deduplication tests plus desktop/mobile screenshots validate the projection.

