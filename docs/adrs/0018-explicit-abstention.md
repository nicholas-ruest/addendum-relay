# ADR-0018: Abstain outside support
Status: Accepted

## Context
No-impact, malformed, oversized, stale, or uncalibrated inputs cannot support a defensible route.
## Alternatives
Return an empty success; guess a checklist; surface an explicit abstention error.
## Decision
Use typed failures and never mint a supported receipt when a required boundary fails.
## Tradeoffs and consequences
Some plausible documents will require manual review. The product avoids converting uncertainty into false assurance.
## Validation evidence
Application and adapter rejection tests cover no-edge, stale, malformed, and missing-receipt states.

