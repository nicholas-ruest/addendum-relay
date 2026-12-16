# ADR-0002: Rust owns product semantics
Status: Accepted

## Context
Routing, validation, evidence identity, persistence, and review transitions must not drift between browser and tests.
## Alternatives
Duplicate TypeScript rules; a server-only Rust API; Rust/WASM contracts with presentation-only TypeScript.
## Decision
Implement all domain and frontier behavior in Rust crates and expose narrow generated WASM bindings.
## Tradeoffs and consequences
Builds require the WASM target and wasm-pack; browser startup fails explicitly if WASM cannot load. TypeScript remains simpler and cannot silently substitute semantics.
## Validation evidence
`wasm-api`, contract drift checks, and zero handwritten JavaScript enforce the boundary.

