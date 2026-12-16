# ADR-0004: Preserve provenance classes
Status: Accepted

## Context
Original requirements, demonstration content, deterministic impact edges, and statistical risk estimates are not equivalent facts.
## Alternatives
Flatten all values; attach free-text notes; carry a closed provenance vocabulary.
## Decision
Use observed, authored, inferred, and predicted classes and display non-claims beside predicted estimates.
## Tradeoffs and consequences
Imports require explicit classification. Users can distinguish source text from the route hypothesis.
## Validation evidence
`contract-model` serialization tests and UI labels keep the vocabulary stable.

