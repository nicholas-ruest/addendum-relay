# ADR-0019: Bound every untrusted input
Status: Accepted

## Context
The public browser app accepts files and editable text without a server-side enforcement layer.
## Alternatives
Trust browser memory; rely only on file size; enforce size/count/identity bounds in browser and Rust.
## Decision
Cap files at one megabyte, extracted text at 200 KB, answer blocks at 50 KB, and collections at 500 items.
## Tradeoffs and consequences
Very large solicitations require manual partitioning. Resource exhaustion and accidental giant imports fail predictably.
## Validation evidence
Boundary tests cover scripts, oversized fields, duplicate identifiers, and collection consistency.

