# ADR-0006: Address answers through stable Lexical blocks
Status: Accepted

## Context
Review routes must focus an answer without losing identity across editing and reload.
## Alternatives
Plain textarea; contenteditable DOM; Meta Lexical with Rust-validated block identifiers.
## Decision
Use Lexical for editing and mirror each answer by its stable answer identifier into `lexical-contract`.
## Tradeoffs and consequences
Rich collaboration and formatting are out of scope, but undo and selection behavior are reliable. Duplicate or oversized blocks are rejected.
## Validation evidence
`lexical-contract` duplicate tests and the edit/reload journey prove block identity.

