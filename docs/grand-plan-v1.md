# Grand Plan v1

This document reranks the next bounded program wave for `condor` after the
first post-foundation descendants on the any-angle, replanning, and pragmatic
navmesh lanes landed on `main`.

## Status

The historical `v0` wave is complete:

- `navmesh-exact-mesh-adapter-v0`
- `benchmark-atlas-foundation-v0`
- `grid-reachability-island-index-v0`
- `any-angle-grid-foundation-v0`
- `practical-navmesh-foundation-v0`
- `dynamic-replanning-foundation-v0`
- `hierarchical-grid-foundation-v0`

The first post-wave descendants from the earlier rerank are also complete:

- `d-star-lite-v0`
- `lazy-theta-star-v0`
- `channel-search-v0`
- `ta-star-v0`
- `prepared-navmesh-foundation-v0`
- `tra-star-v0`

The repo now exposes three plausible next bounded branches in the current
control plane:

1. `anya-v0`
2. `field-d-star-v0`
3. a narrower post-`tra-star-v0` practical-navmesh follow-on under the
   deferred `channel-search-family-v0` branch

This rerank emits `anya-v0` as the next bounded packet and keeps the other two
ordered but deferred.

## Next bounded order

1. `anya-v0`
2. `field-d-star-v0`
3. post-`tra-star-v0` practical-navmesh follow-on

## Why this order

### 1. Anya

This is the highest-leverage immediate descendant on the current evaluator
surfaces.

The repo already has:

- a reusable public `AnyAnglePathfinder` contract in `src/any_angle.rs`
- shared line-of-sight and no-corner-cut helpers
- `ThetaStar` and `LazyThetaStar` on the same lane
- a deterministic any-angle benchmark pack in
  `fixtures/any_angle_benchmark_pack_v0.toml`
- a canonical capture path in `examples/capture_benchmark_report.rs` that is
  already widened for multiple any-angle descendants

The any-angle control plane explicitly treats `Anya` as a later descendant on
that stabilized contract, so `Anya` is now the strongest honest next packet.

### 2. Field D*

`field-d-star-v0` remains a strong second candidate because the replanning
lane already has a public stateful contract plus two concrete descendants.

It stays second because the current replanning design still documents
`FieldDStar` as movement and evaluation widening rather than a drop-in
descendant on the existing 4-way grid contract. That makes it less bounded now
than `Anya`.

### 3. Practical navmesh follow-on

The practical navmesh lane is materially stronger than it was in the previous
rerank:

- `channel-search-v0`
- `ta-star-v0`
- `prepared-navmesh-foundation-v0`
- `tra-star-v0`

Even so, the next practical-navmesh move stays third because the lane no
longer needs a broad family packet. It needs a narrower post-`tra-star-v0`
descendant choice, and the control plane does not yet justify that choice more
strongly than `Anya`.

## Explicit defers

The following items stay intentionally deferred after this rerank:

- `field-d-star-v0` until a float/interpolated replanning surface is justified
- further pragmatic-navmesh family rebundling until one concrete
  post-`tra-star-v0` descendant outranks the alternatives
- atlas/corpus or benchmark-harness reopen work without fresh rerank evidence
- interactive visual lab
- MAPF

## Research basis

This rerank is repo-grounded rather than a fresh external research pass. It
reuses the current local evidence captured in:

- `docs/pathfinding-program.md`
- `specs/any-angle-grid-foundation-v0/`
- `specs/lazy-theta-star-v0/`
- `specs/dynamic-replanning-foundation-v0/`
- `specs/d-star-lite-v0/`
- `specs/_handoff.md`
- `loops/_handoff.md`

The new decision comes from the implemented surfaces and current evaluator
honesty, not from reopening the broader research question.

## Control-plane impact

This rerank carries forward through:

- `loops/grand-plan-integration/artifacts/C003-next-wave-rerank-keep.md`
- `loops/grand-plan-integration/artifacts/C004-post-practical-navmesh-rerank-emit-spec.md`
- `specs/anya-v0/`

`docs/grand-plan-v0.md` remains the historical basis for the landed seven-pack
wave. `docs/grand-plan-v1.md` is now the current rerank baseline for what
should come next.

## 2026-03-15 control-plane delta

`loops/post-tra-star-selection/` cycle `C001` narrowed the generic
post-`tra-star-v0` placeholder and emitted one concrete follow-on:
`specs/tra-star-portal-transition-cache-v0/`.

Practical-navmesh ordering is now:
1. `tra-star-portal-transition-cache-v0` (ready descendant)
2. broader post-`tra-star-v0` alternatives (deferred behind further narrowing)

`field-d-star-v0` remains deferred until float/interpolated movement and
evaluation widening is justified.

## 2026-03-15 control-plane delta (waypoint policy narrowing)

`loops/waypoint-database-selection/` cycle `C001` emitted one concrete
reuse-first post-cache practical-navmesh descendant:
`specs/tra-star-waypoint-database-static-v0/`.

Chosen policy:
- construction: deterministic static waypoint database at prepare-time from
  existing prepared portal/connectivity surfaces
- invalidation: rebuild-only replacement when the prepared artifact is rebuilt

Practical-navmesh ranked next move is now:
1. `tra-star-waypoint-database-static-v0` (ready packet)
2. other waypoint-policy variants (lazy insertion, adaptive/multi-tier)
   deferred behind further narrowing
3. broader cross-query cache-family bundles and mesh-repartitioning
   substrate work remain deferred

`field-d-star-v0` remains deferred until float/interpolated replanning
widening is justified.

## 2026-03-15 control-plane delta (post-waypoint rerank)

`loops/grand-plan-integration/` cycle `C006` reranked after
`tra-star-waypoint-database-static-v0` landed and closed `blocked`.

Comparison result:
- bounded replanning-surface packet under the `FieldDStar` branch: not
  implementation-ready yet because the widening scope is still under-narrowed
- further post-waypoint practical-navmesh follow-on: also not yet
  implementation-ready because one concrete descendant remains unselected

Smallest honest next move is a short post-waypoint practical-navmesh narrowing
loop that selects exactly one concrete reuse-first descendant.

Defer stance remains:
- keep `field-d-star-v0` deferred until a bounded float/interpolated widening
  packet is itself narrowed to implementation-ready scope
- keep broad practical-navmesh family rebundling and ad hoc successor guesses
  deferred

## 2026-03-15 control-plane delta (post-waypoint-selection)

`loops/post-waypoint-selection/` cycle `C001` emitted one concrete next
practical-navmesh descendant after
`tra-star-waypoint-database-static-v0`:
`specs/tra-star-waypoint-database-lazy-query-v0/`.

Ranked practical-navmesh next move from this delta:
1. `tra-star-waypoint-database-lazy-query-v0`
2. adaptive or multi-tier waypoint policy variants (deferred)
3. hybrid waypoint-plus-broader cache-family bundles (deferred)

Why this outranks nearest alternatives now:
- smallest reuse-first slice still open after the static waypoint packet
- reuses landed prepared substrate and current navmesh preprocess/query report
  surfaces
- avoids reopening policy-family bundling and disallowed non-reuse branches

## 2026-03-15 control-plane delta (lazy-query landing)

`tra-star-waypoint-database-lazy-query-v0` is now landed.

Next honest move from this baseline is to rerun `loops/grand-plan-integration/`
for one bounded cross-lane rerank, rather than guessing the next
practical-navmesh descendant directly.

Defer stance unchanged:
- keep `field-d-star-v0` deferred until a bounded float/interpolated widening
  packet is narrowed
- keep adaptive/multi-tier waypoint policy families, hybrid waypoint bundles,
  and mesh-repartitioning deferred until selected by a later bounded loop

## 2026-03-15 control-plane delta (C007 post-lazy-query rerank)

`loops/grand-plan-integration/` cycle `C007` reranked after
`tra-star-waypoint-database-lazy-query-v0` landed and closed `blocked`.

Rerank result:
- `field-d-star-v0` remains deferred because no bounded float/interpolated
  replanning-surface widening packet is narrowed to implementation-ready scope
- practical-navmesh remains the leading immediate lane, but one concrete
  post-lazy-query descendant is still unselected

Smallest honest next move: run `loops/post-lazy-waypoint-selection/` `C001`
for one concrete reuse-first practical-navmesh descendant selection.

## 2026-03-15 control-plane delta (post-lazy-waypoint-selection)

`loops/post-lazy-waypoint-selection/` cycle `C001` emitted one concrete next
practical-navmesh descendant after
`tra-star-waypoint-database-lazy-query-v0`:
`specs/tra-star-waypoint-database-adaptive-lru-v0/`.

Ranked practical-navmesh next move from this delta:
1. `tra-star-waypoint-database-adaptive-lru-v0`
2. multi-tier/scored waypoint policy variants (deferred)
3. hybrid waypoint-plus-broader cache-family bundles (deferred)

Why this outranks nearest alternatives now:
- smallest bounded adaptive follow-on after lazy-query insertion
- reuses landed prepared substrate and current navmesh preprocess/query report
  surfaces
- keeps family rebundling and non-practical-navmesh branches deferred

## 2026-03-15 control-plane delta (adaptive-lru landing)

`tra-star-waypoint-database-adaptive-lru-v0` is now landed.

Next honest move from this baseline is to rerun `loops/grand-plan-integration/`
for one bounded cross-lane rerank, rather than guessing another direct
practical-navmesh descendant.

Defer stance unchanged:
- keep `field-d-star-v0` deferred until a bounded float/interpolated widening
  packet is narrowed
- keep multi-tier/scored waypoint policy families, hybrid waypoint bundles,
  and mesh-repartitioning deferred until selected by a later bounded loop
