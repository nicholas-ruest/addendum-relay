# Ruvnet source-derived bridge contracts

Addendum Relay cannot embed the upstream native storage runtimes in a local-first browser WASM application. It therefore adapts bounded semantics behind stable Rust ports. The bridge fixtures are checked into each crate and pin the exact upstream revision used for attribution. These are source-derived adaptations, not claims of API or storage compatibility with the complete projects.

## RuLake coherence bridge

- Upstream: `ruvnet/RuLake` at `c4fe056966917de91021d1f4d45c62d3fd4de94e`, MIT source license. Studied paths: [`crates/core/src/bundle.rs`](https://github.com/ruvnet/RuLake/blob/c4fe056966917de91021d1f4d45c62d3fd4de94e/crates/core/src/bundle.rs) (`Generation`, versioned witnesses, `lineage_id`) and [`crates/core/src/cache.rs`](https://github.com/ruvnet/RuLake/blob/c4fe056966917de91021d1f4d45c62d3fd4de94e/crates/core/src/cache.rs) (generation-bound coherence).
- Stable port: `LeaseBook::{append,resolve,versions}` over `Lease` and `Version`.
- Adapted path: accepted change hashes become append-only versions; epochs must increase; normalized impacted-requirement dependencies are digested; each version records its parent source hash.
- Production execution: `application::analyze` appends the persisted lease, resolves the current source/epoch, and rejects a divergent dependency set before routing.
- Fixture: `crates/rulake-adapter/fixtures/bridge-contract.json`.
- Removal ablation: empty, stale, or dependency-divergent coherence data prevents analysis; a route cannot silently survive a different accepted addendum.
- Replacement/rollback: replace only the adapter behind the `LeaseBook` port. Persisted `CoherenceLease` remains the interchange type; rollback selects the previous append-only `Version` rather than mutating one in place.

## AgentDB episodic bridge

- Upstream: `ruvnet/agentdb` at `84081e21afa383f7f0849fed96c90b177ce27c8b`, MIT. Studied paths: [`src/controllers/episode-hybrid.ts`](https://github.com/ruvnet/agentdb/blob/84081e21afa383f7f0849fed96c90b177ce27c8b/src/controllers/episode-hybrid.ts) (bounded lexical/dense fusion) and [`src/controllers/ReflexionMemory.ts`](https://github.com/ruvnet/agentdb/blob/84081e21afa383f7f0849fed96c90b177ce27c8b/src/controllers/ReflexionMemory.ts) (episodic outcomes and failure/time filters).
- Stable port: `rank(episodes,tags,RetrievalPolicy)` returning explainable `RankedEpisode` components; `retrieve` remains a compatibility view.
- Adapted path: deterministic hybrid retrieval combines normalized set overlap, corpus IDF, append-order half-life decay, and missed-outcome confidence. Duplicate identities and malformed policies fail closed.
- Production execution: every requirement query runs through the hybrid ranker; the highest prior miss contributes a bounded advisory risk component.
- Fixture: `crates/agentdb-adapter/fixtures/bridge-contract.json`.
- Removal ablation: removing episodic memory removes its bounded prior and measurably lowers routed risk in the application regression; malformed non-empty indexes still fail closed.
- Replacement/rollback: preserve `Episode`, `RetrievalPolicy`, and explainable component scores. A native AgentDB port may replace the implementation if it supplies deterministic bounded results; rollback restores the source-derived in-memory index.

## FACT authority bridge

- Upstream: `ruvnet/FACT` at `252d2549c9aae091eaf6595d6d6b6c2e037b8e4b`, MIT. Studied paths: [`README.md`](https://github.com/ruvnet/FACT/blob/252d2549c9aae091eaf6595d6d6b6c2e037b8e4b/README.md) (static cached context versus fresh live tools), [`src/cache/manager.py`](https://github.com/ruvnet/FACT/blob/252d2549c9aae091eaf6595d6d6b6c2e037b8e4b/src/cache/manager.py) (versioned deterministic cache keys), and [`src/cache/resilience.py`](https://github.com/ruvnet/FACT/blob/252d2549c9aae091eaf6595d6d6b6c2e037b8e4b/src/cache/resilience.py) (rejection/fallback discipline).
- Stable port: transactional `FactStore::{insert,checkpoint,rollback,resolve,snapshot,events}`.
- Adapted path: FACT's static/live distinction and fail-closed resilience become frozen solicitation and live clarification partitions. The local bridge adds explicit conflict detection, sequenced provenance events, and transactional rollback so imported tender state is recoverable.
- Production execution: `application::analyze` imports all persisted facts through `FactStore` and requires the frozen solicitation root before routing.
- Fixture: `crates/fact-adapter/fixtures/bridge-contract.json`.
- Removal ablation: missing frozen authority or any live-over-frozen collision rejects analysis, so clarifications cannot erase the solicitation basis.
- Replacement/rollback: transaction checkpoints restore prior live projections; a future native FACT port must preserve partition authority and the deterministic snapshot contract.

## Licence and provenance boundary

All bridge code in this repository is first-party MIT-licensed code. The upstream names, revisions, and licences are provenance for the source semantics studied; no upstream source file is copied verbatim. Upstream projects retain their own licences and trademarks.
