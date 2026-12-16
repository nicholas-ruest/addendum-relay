# ADR-0013: Separate frozen solicitation facts from live clarifications
Status: Accepted

## Context
New Q&A or addenda can supersede a value but must not erase the original solicitation record.
## Alternatives
Last-write-wins map; append-only untyped list; FACT-derived frozen/live partitions.
## Decision
Prevent a live fact from overwriting a frozen identifier and retain both partitions for analysis.
## Tradeoffs and consequences
Conflicts require a new identity or explicit reconciliation. The original basis stays available for audit and explanation.
## Validation evidence
`fact-adapter` proves overwrite rejection and runs during analysis.

