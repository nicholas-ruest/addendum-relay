# ADR-0023: Use one fail-closed validation command
Status: Accepted

## Context
Local and hosted evidence must exercise the same gates and fail if inventories or artifacts are missing.
## Alternatives
Ad hoc commands; Make targets; a checked shell validation script.
## Decision
Make `./scripts/validate.sh` the sole complete gate, with verbose bounded phase logs and evidence output.
## Tradeoffs and consequences
The command takes longer than focused tests and requires installed Rust/WASM/Node tooling. Reproduction is explicit.
## Validation evidence
CI calls the same script on the candidate SHA and uploads SHA-keyed evidence.

