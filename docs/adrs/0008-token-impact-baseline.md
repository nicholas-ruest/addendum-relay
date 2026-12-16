# ADR-0008: Keep an explainable lexical impact baseline
Status: Accepted

## Context
An opaque semantic model would complicate local execution and make impact edges hard to defend.
## Alternatives
Embedding similarity; LLM classification; normalized shared-term overlap.
## Decision
Use deterministic normalized term overlap and expose the matching terms on every edge.
## Tradeoffs and consequences
Synonyms and paraphrases can be missed, so a zero-edge result abstains. The route remains reproducible and inspectable.
## Validation evidence
`impact-context` tests bind each edge to its matching terms.

