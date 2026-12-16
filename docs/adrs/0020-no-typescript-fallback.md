# ADR-0020: Do not activate a TypeScript semantic fallback
Status: Accepted

## Context
If WASM fails, duplicating routing logic in presentation code would create silent contract drift.
## Alternatives
Best-effort TypeScript fallback; server fallback; explicit unavailable state.
## Decision
Show a fatal boundary message and perform no analysis when the Rust module cannot initialize.
## Tradeoffs and consequences
The app becomes unavailable on unsupported browsers rather than partially functional. Domain behavior has one implementation.
## Validation evidence
The boot error path states that no semantic fallback activated; source scans reject handwritten JavaScript.

