# ADR-0003: Split the tender lifecycle into ten bounded contexts
Status: Accepted

## Context
Opportunity identity, source evidence, requirements, answers, changes, impacts, routing, review, persistence, and receipts have different invariants.
## Alternatives
One application model; technical-layer modules; ten domain boundaries with an explicit context map.
## Decision
Use ten named DDD contexts and anti-corruption boundaries for editor, extractor, chart, and Ruvnet adapters.
## Tradeoffs and consequences
There are more interfaces and crates, but ownership and test failures are localized. Cross-context joins occur only in `application`.
## Validation evidence
`docs/ddd-inventory.json`, crate tests, and the application composition test exercise every boundary.

