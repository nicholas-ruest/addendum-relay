# ADR-0010: Adjust the route with a sealed split-conformal rank
Status: Accepted

## Context
The LG risk weight must be selected on labelled opportunities that are disjoint from the live workspace and held-out evaluation.
## Alternatives
Live-query tuning; parametric confidence interval; FactorRoute entry-weight calibration.
## Decision
Compute each fixture's first zero-loss entry weight and select the paper's exact finite-sample order statistic without post-calibration tuning.
## Tradeoffs and consequences
The adjustment applies only under exchangeability with the authored population and can be conservative. Invalid or insufficient calibration abstains.
## Validation evidence
`factor-route::calibrate_cases` tests per-opportunity entry weights; production and benchmark import the same sealed fixture while held-out seeds 100–135 remain disjoint.

