# ADR-0022: Release first-party work under MIT
Status: Accepted

## Context
The nightly application contract requires an MIT release while dependencies retain their own licenses.
## Alternatives
Apache-2.0 first-party; dual license; canonical MIT first-party with accurate third-party notices.
## Decision
Use MIT in Cargo, npm, README, UI footer, metadata, and the canonical LICENSE file.
## Tradeoffs and consequences
Patent protections are those of MIT, while Apache-2.0 dependencies remain governed by their upstream terms.
## Validation evidence
The fixed validation script checks first-party manifests and LICENSE text without rewriting dependency licenses.

