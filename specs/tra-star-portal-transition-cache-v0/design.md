# Design -- tra-star-portal-transition-cache-v0

## Bounded descendant

`tra-star-portal-transition-cache-v0` is a single post-`tra-star-v0`
practical-navmesh descendant. It keeps the lane on the existing prepared
substrate and benchmark/report surfaces by adding one prepared `TRA*`
portal-transition cache strategy.

Normative cut:
- one prepared `TRA*` portal-transition cache strategy only
- static navmesh
- repeated-query prepared artifact on top of landed `PreparedNavmesh`
- reuse existing corridor materialization and funnel/string-pulling surfaces
- bounded navmesh preprocess/query benchmark and report coverage only
- no rebundled family rollout
- no waypoint-database family packet
- no mesh-repartitioning substrate packet
- no broader cache-family bundle beyond this one strategy

## Why this outranks nearest alternatives

Candidate comparison was constrained to practical-navmesh follow-ons that reuse
the landed prepared substrate and current benchmark/report surfaces.

Selected:
- portal-transition cache descendant (`tra-star-portal-transition-cache-v0`)
  - reuses prepared portal and neighbor lookup hooks already exposed for `TRA*`
  - fits current preprocess/query benchmark shape and navmesh report capture
  - stays bounded to one strategy

Deferred nearest alternatives:
- waypoint-database descendant
  - still needs a broader policy choice around waypoint construction and
    invalidation semantics than this cycle can narrow honestly
- broader cross-query cache-family bundle
  - still bundles multiple incompatible cache semantics instead of one
    implementation-ready packet
- mesh-repartitioning substrate follow-on
  - changes substrate shape instead of reusing the landed prepared substrate

## Repo-grounded basis

- `prepared-navmesh-foundation-v0` already landed a reusable prepared builder
  and prepared query substrate.
- `tra-star-v0` already landed a bounded prepared `TRA*` descendant and
  explicitly deferred broader post-`TRA*` policy families.
- The navmesh benchmark/report lane already captures practical-navmesh
  descendants and already supports preprocess/query measurement patterns.
- These surfaces are sufficient to emit one narrow cache descendant now without
  reopening contract/substrate redesign.

## Approach

1. Add one descendant-specific prepared cache shape that augments the existing
   `TRA*` prepared artifact with portal-transition reuse state.
2. Preserve current endpoint validation, reachability, corridor extraction, and
   path materialization semantics by reusing existing prepared/navmesh helpers.
3. Keep the cache policy deterministic and static-navmesh scoped.
4. Extend bounded benchmark/report wiring only enough to capture this
   descendant on the current navmesh pack.
5. Require explicit parity checks against baseline `TRA*` path quality so the
   packet remains a performance-policy follow-on, not a correctness regression.

## Reuse targets

- `src/navmesh/prepared.rs`
- `src/navmesh/corridor.rs`
- `src/navmesh/funnel.rs`
- `src/algorithms/tra_star.rs`
- `examples/capture_benchmark_report.rs`
- `benches/baseline.rs`
- `tests/tra_star_v0.rs`

## Deferred work

The following remain explicitly deferred after this packet:
- waypoint-database descendants
- multi-policy cache-family packets beyond one portal-transition strategy
- mesh-repartitioning and other substrate-changing practical-navmesh work
- dynamic-navmesh updates
- rebundled `Channel Search` / `TA*` / `TRA*` family rollout

## Verification plan

- add deterministic correctness coverage for cached `TRA*` queries
- assert invalid-start, invalid-goal, and no-path parity with baseline `TRA*`
- assert path endpoint/walkability invariants and scenario-level cost parity
- add bounded preprocess/query benchmark/report coverage on the current navmesh
  pack
- run `cargo fmt --all`
- run `cargo clippy --all-targets --all-features -- -D warnings`
