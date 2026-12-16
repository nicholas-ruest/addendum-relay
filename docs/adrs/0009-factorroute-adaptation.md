# ADR-0009: Adapt FactorRoute to review-set selection
Status: Accepted

## Context
Redundant impact-detection strategies can fail together, while their flagged answer sets create different review costs.
## Alternatives
Review everything; independence-LG routing; marginal-preserving one-factor correlated strategy selection.
## Decision
Use preregistered Clayton links, complementary incremental-coverage ordering, and the LG entry-weight depth rule across redundant detectors; map the selected detector union back to answers.
## Tradeoffs and consequences
This is an application-specific adaptation, not the paper's fitted model or guarantee. Parameters and authored detector outcomes can be wrong and are bounded non-claims.
## Validation evidence
The held-out benchmark compares the candidate with an independence baseline and checks replay.

