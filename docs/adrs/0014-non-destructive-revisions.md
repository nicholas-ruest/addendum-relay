# ADR-0014: Reopen answers non-destructively
Status: Accepted

## Context
Bid authors need to revise an answer while retaining the accepted predecessor and its provenance.
## Alternatives
In-place overwrite; full event sourcing; bounded previous-text revision receipt.
## Decision
The answer aggregate returns current and previous text, then mints a receipt over both values.
## Tradeoffs and consequences
The browser stores only the latest workspace plus receipt, not a full collaborative history. Accidental silent erasure is prevented at the domain boundary.
## Validation evidence
`answer-context` and application revision tests assert predecessor retention.

