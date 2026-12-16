# ADR-0016: Version and validate snapshots
Status: Accepted

## Context
Local-first users need portable state and a deterministic restart path.
## Alternatives
Unversioned localStorage; IndexedDB schema; version-two JSON with workspace validation and immutable revision history.
## Decision
Export compact JSON carrying an explicit version and validate all links and bounds before import.
## Tradeoffs and consequences
Only version two is supported in this release; migrations require future explicit adapters. Snapshots are human-readable but not encrypted.
## Validation evidence
`snapshot-context` round trips accepted state and rejects malformed content.

