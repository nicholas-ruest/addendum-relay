# ADR-0012: Keep episodic priors advisory
Status: Accepted

## Context
Prior misses can help prioritize similar requirement families but cannot prove the current answer is impacted.
## Alternatives
Ignore history; let history determine selection; use AgentDB-derived retrieval as a bounded additive prior.
## Decision
Retrieve a deterministic Jaccard-nearest episode and cap its risk contribution while preserving observed impact separately.
## Tradeoffs and consequences
Sparse tags reduce usefulness and biased history can skew order. The UI never labels memory as source evidence.
## Validation evidence
`agentdb-adapter` tests ranking and `application` executes the prior path.

