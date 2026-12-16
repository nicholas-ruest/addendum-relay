# ADR-0024: Deploy the exact validated SHA to GitHub Pages
Status: Accepted

## Context
A repository link is not a delivered application; the no-login interaction must be verified from the same commit.
## Alternatives
Local-only demo; third-party paid host; dependent Pages job after validation.
## Decision
Build Pages only after the fixed gate passes and publish the exact workflow SHA.
## Tradeoffs and consequences
GitHub Pages cannot set all desired response headers and propagation may lag. Deployment remains free and anonymously accessible.
## Validation evidence
The workflow records the SHA and browser verification checks the public journey and console.

