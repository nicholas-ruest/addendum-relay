# ADR-0011: Bind cached impacts to source hash and epoch
Status: Accepted

## Context
A route computed from an earlier addendum must not silently survive a newer accepted source.
## Alternatives
No cache; time-based expiry; RuLake-derived source hash plus monotonic epoch lease.
## Decision
Require both source digest and change-set epoch to match before cached requirement identifiers are readable.
## Tradeoffs and consequences
Any accepted source change invalidates the route and incurs recomputation. Stale reuse becomes explicit rather than fast but wrong.
## Validation evidence
`rulake-adapter` rejects a stale epoch and is executed in every application analysis.

