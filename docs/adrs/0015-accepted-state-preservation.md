# ADR-0015: Preserve accepted state on rejected input
Status: Accepted

## Context
An invalid HTML or JSON import must not destroy a route already under review.
## Alternatives
Clear then import; mutate incrementally; validate a candidate and swap only after success.
## Decision
Hold the previous workspace, validate entirely through Rust, and replace/persist only after successful analysis.
## Tradeoffs and consequences
Imports temporarily use extra memory but remain bounded to one megabyte. Recovery is immediate and deterministic.
## Validation evidence
Snapshot tests and the adversarial browser journey assert the prior receipt remains visible.

