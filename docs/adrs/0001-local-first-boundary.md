# ADR-0001: Keep opportunity data local-first
Status: Accepted

## Context
Tender drafts, contacts, deadlines, and unpublished evidence are commercially sensitive. The application needs a no-login live demonstration without requiring a hosted data store.
## Alternatives
Hosted multi-tenant persistence; encrypted sync; browser-local state with explicit export.
## Decision
Keep accepted workspaces in browser storage, run domain behavior in Rust/WASM, and make JSON export/import explicit.
## Tradeoffs and consequences
Teams do not receive collaboration or backup automatically; a cleared browser loses unsaved state. The demo can remain public while user data stays on the device.
## Validation evidence
`snapshot-context` validates versioned imports; adversarial imports preserve accepted state; the restart journey reloads the receipt.

