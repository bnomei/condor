# Design -- tra-star-waypoint-database-static-v0

## Bounded descendant

`tra-star-waypoint-database-static-v0` is one post-cache practical-navmesh
descendant above `tra-star-portal-transition-cache-v0`.

Normative cut:
- one static waypoint-database construction policy only
- construction at prepared-artifact build time from existing prepared portal
  connectivity surfaces
- invalidation policy: full database replacement only when the prepared
  artifact is rebuilt
- static navmesh scope only
- bounded preprocess/query benchmark-report coverage on existing navmesh pack
- no cross-query family rebundling
- no mesh-repartitioning or other substrate-changing packets

## Why this policy outranks nearest waypoint alternatives

Selected policy:
- static prepared waypoint-database with rebuild-only invalidation
  - reuses landed prepared portal/connectivity substrate directly
  - keeps semantics deterministic under current static-navmesh assumptions
  - fits existing preprocess/query benchmark-report surfaces without schema or
    pack widening

Deferred nearest alternatives:
- lazy query-time waypoint insertion and memoization
  - policy is less bounded because insertion thresholds and persistence scope
    remain ambiguous for deterministic benchmark parity
- adaptive eviction or multi-tier waypoint cache variants
  - still bundle multiple incompatible policies and tuning knobs
- hybrid waypoint plus broader cache-family packets
  - exceed one-descendant scope by reopening cross-query family bundling

## Repo-grounded basis

- `prepared-navmesh-foundation-v0` already provides reusable prepared builder,
  endpoint resolution, connectivity, corridor seeding, and portal lookup hooks.
- `tra-star-v0` and `tra-star-portal-transition-cache-v0` already established
  bounded prepared descendants and deterministic preprocess/query capture on
  current navmesh surfaces.
- Remaining gap from `post-tra-star-selection/C002` is policy narrowing, not
  substrate capability.

## Approach

1. Add one prepared `TRA*` waypoint-database artifact variant that composes
   existing prepared portal/connectivity surfaces.
2. Keep waypoint construction deterministic at prepare-time.
3. Tie invalidation to prepared-artifact rebuild only (static navmesh).
4. Reuse existing query semantics and path materialization behavior.
5. Extend bounded benchmark/report wiring only enough to capture this one
   descendant on the existing navmesh pack.

## Reuse targets

- `src/navmesh/prepared.rs`
- `src/algorithms/tra_star.rs`
- `src/navmesh/corridor.rs`
- `src/navmesh/funnel.rs`
- `examples/capture_benchmark_report.rs`
- `benches/baseline.rs`
- `tests/tra_star_portal_transition_cache_v0.rs`

## Deferred work

- lazy insertion waypoint policies
- adaptive eviction or multi-tier waypoint policy families
- broader cross-query cache-family rebundling
- mesh-repartitioning and other substrate-changing practical-navmesh packets
- dynamic-navmesh update handling

## Verification plan

- add deterministic correctness coverage for the selected static waypoint
  policy on existing invalid/no-path/path endpoint invariants
- assert parity against baseline prepared `TRA*` path quality
- add bounded preprocess/query benchmark-report capture for this descendant on
  the existing navmesh pack
- run `cargo fmt --all`
- run `cargo clippy --all-targets --all-features -- -D warnings`
