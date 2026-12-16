# ADR-0005: Extract HTML with Mozilla Readability behind Rust validation
Status: Accepted

## Context
Procurement addenda are often saved HTML pages containing navigation, scripts, and unrelated chrome.
## Alternatives
Raw DOM text; server scraping; browser Readability followed by a bounded Rust anti-corruption boundary.
## Decision
Run `@mozilla/readability` in the browser, then send only extracted text through `html-boundary` before state replacement.
## Tradeoffs and consequences
Layout and attachments are not preserved; extraction can abstain. Scripts, empty output, and oversized text fail closed.
## Validation evidence
`html-boundary` rejection tests and the adversarial import browser journey cover the boundary.

