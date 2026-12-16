# ADR-0017: Mint deterministic SHA-256 receipts
Status: Accepted

## Context
Routes and revisions need a compact identity that survives reload and supports replay checks.
## Alternatives
Random UUID; timestamps; SHA-256 over deterministic JSON.
## Decision
Hash serialized accepted inputs and decisions and display the first sixteen hexadecimal characters.
## Tradeoffs and consequences
The short display is not a digital signature or third-party timestamp. Identical inputs produce identical receipts.
## Validation evidence
`receipt-context` tests determinism and benchmark replay requires identical routes.

