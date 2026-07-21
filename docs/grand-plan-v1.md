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

## 2026-03-15 control-plane delta (interpolated replanning landing)

`interpolated-replanning-foundation-v0` is now landed.

That resolves the explicit replanning-lane blocker recorded throughout the
earlier reranks:

- the repo now has a sibling interpolated replanning contract
- deterministic interpolated update traces are tracked in-repo
- capture/reporting already distinguishes the integer and interpolated lanes

From this baseline, the next honest control-plane move is no longer another
surface-widening packet. It is one bounded rerank between the now-ready
`field-d-star-v0` descendant and the still-parked post-cost-aware
practical-navmesh branch.

## 2026-03-15 control-plane delta (C011 post-interpolated rerank)

`loops/grand-plan-integration/` cycle `C011` reranked after
`interpolated-replanning-foundation-v0` landed and emitted
`specs/field-d-star-v0/`.

Ranked next move from this delta:
1. `field-d-star-v0`
2. post-cost-aware practical-navmesh follow-on, still parked until one
   concrete descendant exists

Why this outranks the parked alternative now:

- the only explicit replanning blocker was the missing interpolated surface,
  and that blocker is now resolved
- the new interpolated lane already has deterministic fixtures and a distinct
  capture/report path, so `FieldDStar` is now a bounded descendant packet
- the practical-navmesh lane still cannot emit one concrete post-cost-aware
  descendant honestly from repo evidence

## 2026-03-15 control-plane delta (C008 post-adaptive-LRU rerank)

`loops/grand-plan-integration/` cycle `C008` reranked after
`tra-star-waypoint-database-adaptive-lru-v0` landed and closed `blocked`.

Rerank result:
- `field-d-star-v0` remains deferred because no bounded float/interpolated
  replanning-surface widening packet is narrowed to implementation-ready scope
- practical-navmesh remains the leading immediate lane, but one concrete
  post-adaptive-LRU descendant is still unselected

Smallest honest next move: run one short post-adaptive-LRU practical-navmesh
narrowing cycle to select exactly one concrete reuse-first descendant.

Defer stance remains:
- keep `field-d-star-v0` deferred until a bounded float/interpolated widening
  packet is itself narrowed to implementation-ready scope
- keep multi-tier/scored waypoint policy families, hybrid bundles, mesh-
  repartitioning, and broad family rebundling deferred until a single concrete
  descendant is selected

## 2026-03-15 control-plane delta (post-adaptive-lru-selection)

`loops/post-adaptive-lru-selection/` cycle `C001` emitted one concrete next
practical-navmesh descendant after
`tra-star-waypoint-database-adaptive-lru-v0`:
`specs/tra-star-waypoint-database-two-tier-lru-v0/`.

Ranked practical-navmesh next move from this delta:
1. `tra-star-waypoint-database-two-tier-lru-v0`
2. scored/cost-aware waypoint eviction policy variants (deferred)
3. broader multi-tier variants beyond one fixed two-tier shape (deferred)
4. hybrid waypoint-plus-broader cache-family bundles (deferred)

Why this outranks nearest alternatives now:
- smallest bounded refinement after adaptive-LRU that still reuses existing
  prepared portal/connectivity surfaces and recency signals
- no new scoring-control or evaluation-coupled policy knobs are required
- avoids reopening policy-family bundling and disallowed non-reuse branches

## 2026-03-15 control-plane delta (two-tier-lru landing)

`tra-star-waypoint-database-two-tier-lru-v0` is now landed.

Next honest move from this baseline is to rerun `loops/grand-plan-integration/`
for one bounded cross-lane rerank, rather than guessing another direct
practical-navmesh descendant.

Defer stance unchanged:
- keep `field-d-star-v0` deferred until a bounded float/interpolated widening
  packet is narrowed
- keep scored/cost-aware waypoint policy families, broader multi-tier family
  variants beyond this fixed shape, hybrid bundles, and mesh-repartitioning
  deferred until selected by a later bounded loop

## 2026-03-15 control-plane delta (C009 post-two-tier-LRU rerank)

`loops/grand-plan-integration/` cycle `C009` reranked after
`tra-star-waypoint-database-two-tier-lru-v0` landed and closed `blocked`.

Rerank result:
- `field-d-star-v0` remains deferred because no bounded float/interpolated
  replanning-surface widening packet is narrowed to implementation-ready scope
- practical-navmesh remains the leading immediate lane, but one concrete
  post-two-tier-LRU descendant is still unselected

Smallest honest next move: run one short post-two-tier-LRU practical-navmesh
narrowing cycle to select exactly one concrete reuse-first descendant.

Defer stance remains:
- keep `field-d-star-v0` deferred until a bounded float/interpolated widening
  packet is itself narrowed to implementation-ready scope
- keep scored/cost-aware waypoint policy families, broader multi-tier family
  variants beyond one fixed packet, hybrid bundles, mesh-repartitioning, and
  broad family rebundling deferred until a single concrete descendant is
  selected

## 2026-03-15 control-plane delta (post-two-tier-lru-selection)

`loops/post-two-tier-lru-selection/` cycle `C001` emitted one concrete next
practical-navmesh descendant after
`tra-star-waypoint-database-two-tier-lru-v0`:
`specs/tra-star-waypoint-database-cost-aware-eviction-v0/`.

Ranked practical-navmesh next move from this delta:
1. `tra-star-waypoint-database-cost-aware-eviction-v0`
2. broader scored/cost-aware policy families beyond one fixed formula packet
   (deferred)
3. broader multi-tier waypoint-policy families beyond bounded descendants
   (deferred)
4. hybrid waypoint-plus-broader cache-family bundles (deferred)

Why this outranks nearest alternatives now:
- smallest bounded refinement after two-tier LRU that still reuses existing
  prepared portal/connectivity surfaces and current query-local signals
- fixed-formula scope avoids reopening family-level scoring/tuning bundles
- avoids reopening policy-family rebundling and disallowed non-reuse branches

## 2026-03-15 control-plane delta (cost-aware-eviction landing)

`tra-star-waypoint-database-cost-aware-eviction-v0` is now landed.

Next honest move from this baseline is to rerun `loops/grand-plan-integration/`
for one bounded cross-lane rerank, rather than guessing another direct
practical-navmesh descendant.

Defer stance unchanged:
- keep `field-d-star-v0` deferred until a bounded float/interpolated widening
  packet is narrowed
- keep broader scored/cost-aware policy families, broader multi-tier policy
  families, hybrid bundles, and mesh-repartitioning deferred until selected by
  a later bounded loop

## 2026-03-15 control-plane delta (C010 post-cost-aware rerank)

`loops/grand-plan-integration/` cycle `C010` reranked after
`tra-star-waypoint-database-cost-aware-eviction-v0` landed and closed
`blocked`.

Rerank result:
- `field-d-star-v0` remains deferred because no bounded float/interpolated
  replanning-surface widening packet is narrowed to implementation-ready scope
- practical-navmesh remains the leading immediate lane, but the remaining
  post-cost-aware choices are still family-level buckets rather than one
  concrete descendant

Smallest honest next move: run one short post-cost-aware practical-navmesh
narrowing cycle and keep blocked if the repo still cannot narrow beyond
family-level buckets.

## 2026-03-15 control-plane delta (post-cost-aware-selection)

`loops/post-cost-aware-selection/` cycle `C001` completed with `blocked`.

No practical-navmesh descendant is emitted from this delta.

Why no descendant can be selected honestly now:
- the repo evidence after the fixed-formula cost-aware packet still names only
  broader scored/cost-aware and broader multi-tier waypoint-policy families
- no concrete post-cost-aware policy slice is documented strongly enough to
  emit one bounded spec without inventing a packet
- hybrid bundles remain explicitly deferred

Defer stance remains:
- keep `field-d-star-v0` deferred until a bounded float/interpolated widening
  packet is narrowed
- keep broader scored/cost-aware policy families, broader multi-tier policy
  families, hybrid bundles, and mesh-repartitioning deferred until a concrete
  descendant exists

## 2026-03-15 control-plane delta (field-d-star-surface-selection)

`loops/field-d-star-surface-selection/` cycle `C001` emitted one concrete
pre-`FieldDStar` widening packet:
`specs/interpolated-replanning-foundation-v0/`.

Ranked replanning next move from this delta:
1. `interpolated-replanning-foundation-v0`
2. direct `field-d-star-v0` (deferred)
3. moving-goal or partial-path replanning variants (deferred)
4. broad replanning family rebundling (deferred)

Why this outranks nearest alternatives now:
- the current replanning lane is still integer-grid and integer-cost
- the repo already proves it can host sibling float-cost lanes cleanly
- direct `field-d-star-v0` would otherwise widen contract and evaluator
  semantics in one packet

Defer stance remains:
- keep direct `field-d-star-v0` deferred until
  `interpolated-replanning-foundation-v0` lands
- keep moving-goal variants, partial-path variants, and broad replanning
  rebundling deferred

## 2026-03-16 packet delta (`field-d-star-v0` landed)

`field-d-star-v0` is now landed as the first descendant on the shared
interpolated replanning lane.

What changed:
- `FieldDStar` now ships on the landed interpolated replanning contract
- shared deterministic interpolated trace-pack coverage now judges
  `FieldDStar` on the same trace pack as the foundation packet
- the interpolated capture/report surface now emits a canonical
  `field-d-star` artifact without changing the interpolated trace schema

Deferred after this landing:
- moving-goal `FieldDStar` variants
- partial-path or fallback replanning variants
- broader replanning rebundling
- broader post-cost-aware practical-navmesh follow-ons

## 2026-03-16 control-plane delta (C012 post-field-d-star rerank)

`loops/grand-plan-integration/` cycle `C012` reranked the program after
`field-d-star-v0` landed and closed `blocked`.

Ranked branches from this baseline:
1. post-`FieldDStar` replanning follow-on
2. post-cost-aware practical-navmesh follow-on

Why blocked:
- the replanning side still narrows only to moving-goal, partial-path, and
  rebundling family buckets
- the practical-navmesh side still narrows only to broader scored/cost-aware
  versus broader multi-tier family buckets
- no concrete bounded descendant can be emitted honestly from either branch
  without inventing a packet

Smallest honest next move:
- keep both branches parked until one concrete descendant is documented
  strongly enough to emit

## 2026-03-16 control-plane delta (post-field-d-star-selection)

`loops/post-field-d-star-selection/` cycle `C001` also closed `blocked`.

Ranked replanning follow-on buckets from this delta:
1. moving-goal `FieldDStar` follow-on
2. partial-path or fallback `FieldDStar` follow-on
3. broader replanning rebundling

Why blocked:
- moving-goal work would require start/goal-update semantics that the current
  landed interpolated contract does not expose yet
- partial-path or fallback work would require return-surface changes beyond
  the bounded descendant shape of `field-d-star-v0`
- broad rebundling remains a family packet rather than one concrete
  descendant

Defer stance remains:
- keep post-`FieldDStar` replanning follow-ons parked until one concrete slice
  is documented strongly enough to emit
- keep the post-cost-aware practical-navmesh lane parked until one concrete
  descendant is documented strongly enough to emit

## 2026-03-16 control-plane delta (post-field-d-star-selection C002)

`loops/post-field-d-star-selection/` cycle `C002` reopened the parked
replanning branch and emitted `specs/moving-goal-replanning-foundation-v0/`.

Selected packet:
1. `moving-goal-replanning-foundation-v0`

Why this is now honest:
- `src/replanning.rs` makes the blocker concrete: the landed
  `InterpolatedGridReplanner` trait exposes `initialize`, `update_cell`,
  `update_cost`, and `replan`, but no explicit goal-update operation
- that missing mutable-goal surface is narrower than the partial-path/fallback
  branch, which still needs a broader result-shape decision
- broad replanning rebundling remains family-level and still does not beat one
  bounded contract packet

Packet boundary:
- add explicit mutable-goal semantics on the interpolated replanning lane
- add deterministic moving-goal trace/report substrate on that same lane
- preserve fixed-goal coexistence on the current landed interpolated surface

Deferred after this emission:
- direct moving-goal `FieldDStar` implementation
- mutable-start or full request-motion policy
- partial-path or fallback return-surface work
- broad replanning rebundling

Exact next move:
- reserve `specs/moving-goal-replanning-foundation-v0/tasks.md` `T001`

## 2026-03-16 packet delta (moving-goal replanning foundation landed)

`moving-goal-replanning-foundation-v0` is now landed as the bounded mutable-
goal widening beside the existing fixed-goal interpolated replanning lane.

Landed scope:
- explicit `InterpolatedMovingGoalReplanner` goal-update semantics on the
  interpolated lane without widening the integer `GridReplanner` contract
- deterministic moving-goal trace fixtures plus capture/report support for the
  foundation packet
- fixed-goal interpolated coexistence preserved on the current result surface

Still deferred after this landing:
- direct moving-goal `FieldDStar`
- mutable-start or full request-motion policy
- partial-path or fallback return-surface work
- broader replanning rebundling

Next honest move:
- rerun `loops/grand-plan-integration/` for one fresh cross-lane rerank from
  the post-moving-goal replanning foundation baseline

## 2026-03-16 control-plane delta (C013 post-moving-goal rerank)

`loops/grand-plan-integration/` cycle `C013` reranked after
`moving-goal-replanning-foundation-v0` landed and emitted one new packet.

Ranked next bounded order from this delta:
1. `field-d-star-moving-goal-v0`
2. partial-path or fallback `FieldDStar` follow-on
3. post-cost-aware practical-navmesh follow-on
4. broader replanning rebundling

Why this order is now honest:

- `moving-goal-replanning-foundation-v0` resolved the explicit goal-update
  blocker on the interpolated replanning lane, so direct moving-goal
  `FieldDStar` work now reuses a landed public surface instead of requiring
  another contract packet
- partial-path or fallback `FieldDStar` work still needs a broader
  return-surface decision than one bounded descendant packet
- the post-cost-aware practical-navmesh branch is still narrowed only to
  broader scored/cost-aware versus broader multi-tier families rather than
  one concrete descendant
- broad replanning rebundling remains a family packet rather than one
  implementation-ready slice

Emitted packet:
- `field-d-star-moving-goal-v0`

Deferred after this rerank:
- mutable-start or full request-motion policy
- partial-path or fallback return-surface work
- broader replanning rebundling
- broader post-cost-aware practical-navmesh policy families

Exact next move:
- reserve `specs/field-d-star-moving-goal-v0/tasks.md` `T001`

## 2026-03-16 packet delta (field-d-star-moving-goal-v0 landed)

`field-d-star-moving-goal-v0` is now landed as the first direct descendant on
the interpolated mutable-goal replanning lane.

Landed scope:
- moving-goal `FieldDStar` reuses the landed `InterpolatedMovingGoalReplanner`
  surface without widening the integer `GridReplanner` contract
- deterministic moving-goal descendant validation stays on the landed
  moving-goal trace pack
- capture/reporting now emits a canonical moving-goal `FieldDStar` artifact
  beside the moving-goal foundation artifact

Still deferred after this landing:
- mutable-start or full request-motion policy
- partial-path or fallback return-surface work
- broader replanning rebundling
- broader post-cost-aware practical-navmesh policy families

Next honest move:
- rerun `loops/grand-plan-integration/` for one fresh cross-lane rerank from
  the post-moving-goal-`FieldDStar` baseline

## 2026-03-16 control-plane delta (C014 post-moving-goal-FieldDStar rerank)

`loops/grand-plan-integration/` cycle `C014` reranked after
`field-d-star-moving-goal-v0` landed and emitted no new packet.

Ranked next bounded order from this delta:
1. partial-path or fallback replanning follow-on
2. post-cost-aware practical-navmesh follow-on
3. broader replanning rebundling

Why no packet is honest yet:

- moving-goal `FieldDStar` is now landed, but the remaining partial-path or
  fallback work still needs a broader return-surface decision before one
  bounded descendant can be emitted honestly
- the post-cost-aware practical-navmesh branch is still narrowed only to
  broader scored/cost-aware versus broader multi-tier families rather than
  one concrete descendant
- broader replanning rebundling remains a family packet rather than one
  implementation-ready slice

Emitted packet:
- none

Deferred after this rerank:
- mutable-start or full request-motion policy
- partial-path or fallback return-surface work
- broader replanning rebundling
- broader post-cost-aware practical-navmesh policy families

Exact next move:
- keep both branches parked until one concrete bounded descendant is
  repo-grounded strongly enough to emit without inventing a packet

## 2026-03-16 control-plane delta (C015 forced partial-path vs post-cost-aware rerank)

`loops/grand-plan-integration/` cycle `C015` forced the next narrowing
decision between the only two allowed candidate branches and emitted no new
packet.

Forced candidate order from this delta:
1. partial-path or fallback replanning return-surface packet
2. post-cost-aware practical-navmesh follow-on

Why neither candidate is honest yet:

- the replanning branch still ranks first, but the repo only documents a
  broader return-surface decision rather than one concrete bounded packet for
  partial-path or fallback semantics
- the practical-navmesh branch still ranks second, and the repo evidence
  remains exactly the same family-level split already captured in
  `post-cost-aware-selection/C001`: broader scored/cost-aware versus broader
  multi-tier policy families, not one concrete descendant

Emitted packet:
- none

Exact next move:
- keep `grand-plan-integration` parked until one of those two branches gains
  one concrete bounded packet boundary that can be emitted without guessing

## 2026-03-16 control-plane delta (partial-path-return-surface-selection C001)

`loops/partial-path-return-surface-selection/` opened as the dedicated
replanning return-surface narrowing loop and completed `C001` with `blocked`.

Why no packet is honest yet:

- the repo still does not define whether partial-path and fallback belong to
  one packet or two narrower packets
- the repo still does not define how any new return surface should coexist
  with both the fixed-goal and mutable-goal interpolated replanning lanes
- the repo still does not define whether the current capture/report substrate
  remains shared or whether a return-surface change would force another
  sibling reporting surface

Emitted packet:
- none

Exact next move:
- keep `partial-path-return-surface-selection` parked until one specific
  partial-path or fallback return-surface slice is documented strongly enough
  to emit without guessing

## 2026-03-16 control-plane delta (partial-path foundation landed)

`partial-path-replanning-foundation-v0` is now landed on the interpolated
replanning lane.

Landed scope:
- one explicit `PartialPath` result surface beside `Found`, `NoPath`,
  `InvalidStart`, and `InvalidGoal`
- one deterministic reusable helper for best partial paths on the interpolated
  lane
- one dedicated partial-path trace pack that fits both fixed-goal and
  mutable-goal interpolated surfaces
- one canonical partial-path foundation capture artifact on the existing
  interpolated report shape

Still deferred after this landing:
- fallback return-surface work
- direct partial-path `FieldDStar`
- mutable-start or broader request-motion policy
- broader replanning rebundling

Next honest move:
- rerun `loops/grand-plan-integration/` for one fresh cross-lane rerank from
  the post-partial-path foundation baseline

## 2026-03-16 control-plane delta (C016 post-partial-path-foundation rerank)

`loops/grand-plan-integration/` cycle `C016` reranked after
`partial-path-replanning-foundation-v0` landed and emitted one new packet.

Ranked next bounded order from this delta:
1. `field-d-star-partial-path-v0`
2. post-cost-aware practical-navmesh follow-on
3. fallback return-surface follow-on
4. broader replanning rebundling

Why this order is now honest:

- `partial-path-replanning-foundation-v0` resolved the explicit shared
  partial-path return-surface blocker on the interpolated replanning lane
- direct `FieldDStar` partial-path work now reuses a landed
  result/helper/trace substrate instead of inventing a packet boundary
- post-cost-aware practical-navmesh remains parked because it still narrows
  only to broader scored/cost-aware versus broader multi-tier families
- fallback remains broader and more ambiguous than one direct partial-path
  descendant

Emitted packet:
- `field-d-star-partial-path-v0`

Deferred after this rerank:
- fallback return-surface work
- mutable-start or broader request-motion policy
- broader replanning rebundling
- broader post-cost-aware practical-navmesh policy families

Exact next move:
- reserve `specs/field-d-star-partial-path-v0/tasks.md` `T001`

## 2026-03-16 packet delta (field-d-star-partial-path-v0 landed)

`field-d-star-partial-path-v0` is now landed as the first direct partial-path
descendant on the interpolated replanning lane.

Landed scope:
- `FieldDStar` now reuses the landed partial-path result/helper substrate on
  both the fixed-goal and mutable-goal interpolated lanes
- deterministic descendant validation stays on the landed partial-path trace
  pack
- capture/reporting now emits a canonical partial-path `FieldDStar` artifact
  beside the partial-path foundation artifact

Still deferred after this landing:
- fallback return-surface work
- mutable-start or broader request-motion policy
- broader replanning rebundling
- broader post-cost-aware practical-navmesh policy families

Next honest move:
- rerun `loops/grand-plan-integration/` for one fresh cross-lane rerank from
  the post-`field-d-star-partial-path-v0` baseline

## 2026-03-16 control-plane delta (C017 post-field-d-star-partial-path rerank)

`loops/grand-plan-integration/` cycle `C017` reranked after
`field-d-star-partial-path-v0` landed and emitted no new packet.

Ranked next bounded order from this delta:
1. fallback return-surface follow-on
2. post-cost-aware practical-navmesh follow-on
3. broader replanning rebundling

Why no packet is honest yet:

- fallback now leads the replanning branch, but it still needs a broader
  return-surface decision than one bounded descendant packet
- the post-cost-aware practical-navmesh branch remains parked because the repo
  still documents only broader scored/cost-aware versus broader multi-tier
  families rather than one concrete descendant
- broader replanning rebundling remains a family packet rather than one
  implementation-ready slice

Emitted packet:
- none

Exact next move:
- keep `grand-plan-integration` parked until either one specific fallback
  return-surface packet or one concrete post-cost-aware practical-navmesh
  descendant is documented strongly enough to emit without guessing

## 2026-03-16 control-plane delta (fallback foundation selection and C018 rerank)

`loops/fallback-return-surface-selection/` cycle `C001` narrowed the parked
fallback branch and emitted `fallback-replanning-foundation-v0` as the shared
degenerate start-only fallback surface on the interpolated lane.

`fallback-replanning-foundation-v0` is now implemented and validated through:
- `src/replanning.rs`
- `src/lib.rs`
- `fixtures/interpolated_fallback_replan_trace_pack_v0.toml`
- `tests/fallback_replanning_foundation_v0.rs`
- `examples/capture_replan_report.rs`
- `docs/benchmark-harness-v0.md`
- `artifacts/benchmark-reports/fallback-foundation-interpolated-fallback-replan-trace-pack-v0-alpha.json`

`loops/grand-plan-integration/` cycle `C018` reranked after that landing and
emitted `field-d-star-fallback-v0` as the next bounded descendant.

Why this packet is honest now:

- the shared fallback surface, deterministic trace pack, and canonical report
  path are now landed on the interpolated replanning lane
- direct fallback `FieldDStar` is now reuse-first and low ambiguity
- the post-cost-aware practical-navmesh branch still remains family-level

Exact next move:
- reserve `T001` in `specs/field-d-star-fallback-v0/tasks.md`

## 2026-03-16 control-plane delta (C019 post-field-d-star-fallback rerank)

`field-d-star-fallback-v0` is now implemented and validated through:
- `src/algorithms/field_d_star.rs`
- `tests/field_d_star_fallback_v0.rs`
- `examples/capture_replan_report.rs`
- `docs/benchmark-harness-v0.md`
- `artifacts/benchmark-reports/field-d-star-fallback-interpolated-fallback-replan-trace-pack-v0-alpha.json`

`loops/grand-plan-integration/` cycle `C019` reranked after that landing and
emitted no new packet.

Ranked next bounded order from this delta:
1. concrete post-cost-aware practical-navmesh descendant
2. broader replanning rebundling

Why no packet is honest yet:

- the practical-navmesh branch still only narrows to broader scored/cost-aware
  versus broader multi-tier families rather than one concrete descendant
- the remaining replanning work is broader rebundling rather than one bounded
  follow-on packet

Emitted packet:
- none

Exact next move:
- keep `grand-plan-integration` parked until one concrete post-cost-aware
  practical-navmesh descendant is documented strongly enough to emit without
  guessing

## 2026-03-16 control-plane delta (post-cost-aware-selection C002)

`loops/post-cost-aware-selection/` cycle `C002` completed with `blocked`.

No practical-navmesh descendant is emitted from this delta.

Why no descendant can be selected honestly now:
- the landed cost-aware eviction packet already absorbs the obvious reuse-
  first combination of one fixed cost-aware formula plus one fixed segmented
  probation/protected cache shape
- the remaining repo-grounded choices are still broader policy families such
  as alternate scoring formulas, alternate admission policy, or broader
  multi-tier structure
- emitting another packet from the current evidence would invent a descendant
  name rather than reuse a documented control-plane boundary

Defer stance remains:
- keep concrete post-cost-aware practical-navmesh work parked until one
  narrower policy slice is documented strongly enough to emit

## 2026-03-16 control-plane delta (post-cost-aware-selection C003)

`loops/post-cost-aware-selection/` cycle `C003` completed with `blocked`.

No practical-navmesh descendant is emitted from this delta.

Why no descendant can be selected honestly now:
- the landed cost-aware eviction packet already absorbs the obvious reuse-
  first combination of one fixed cost-aware formula plus one fixed segmented
  probation/protected cache shape
- the remaining practical-navmesh branch now sharpens to admission/retention
  as the next decision surface, but the repo still does not document one
  concrete descendant name, threshold, or invariant boundary for that slice
- alternate scoring formulas and broader multi-tier structure remain co-equal
  family-level alternatives, so emitting a packet here would still invent a
  boundary rather than reuse a documented one

Defer stance remains:
- keep concrete post-cost-aware practical-navmesh work parked until one
  narrower admission/retention slice is documented strongly enough to emit

## 2026-03-16 control-plane delta (post-cost-aware-selection C004)

`loops/post-cost-aware-selection/` cycle `C004` completed with `emit-spec`.

Emitted packet:
- `specs/tra-star-waypoint-database-fixed-admission-threshold-v0/`

Why this descendant is honest now:
- the program-level decision explicitly selects fixed admission threshold as
  the remaining practical-navmesh decision boundary, so the loop does not need
  to reopen the broader admission/retention family question
- the landed cost-aware packet already provides the segmented probation/
  protected cache shape and deterministic portal-cost signal needed for one
  admission-only refinement
- the repo fixture packs distinguish `2.0`-length and `3.0`-length portal
  segments, so a fixed `2.5` threshold is concrete and testable on current
  prepared `TRA*` surfaces

Exact next move:
- reserve `T001` in
  `specs/tra-star-waypoint-database-fixed-admission-threshold-v0/tasks.md`

## 2026-03-16 control-plane delta (fixed-admission-threshold landing and C020 rerank)

`tra-star-waypoint-database-fixed-admission-threshold-v0` is now implemented
and validated through:
- `src/algorithms/tra_star.rs`
- `src/lib.rs`
- `tests/tra_star_waypoint_database_fixed_admission_threshold_v0.rs`
- `examples/capture_benchmark_report.rs`
- `benches/baseline.rs`
- `artifacts/benchmark-reports/tra-star-waypoint-database-fixed-admission-threshold-navmesh-benchmark-pack-v0-alpha.json`

`loops/grand-plan-integration/` cycle `C020` reranked after that landing and
emitted no new packet.

Ranked next bounded order from this delta:
1. one narrower post-threshold practical-navmesh descendant
2. broader replanning rebundling

Why no packet is honest yet:
- the practical-navmesh branch has advanced by one concrete descendant, but
  the remaining follow-ons still collapse to broader post-threshold family
  buckets rather than one concrete packet
- the remaining replanning work is still broader rebundling rather than one
  bounded follow-on packet

Emitted packet:
- none

Exact next move:
- keep `grand-plan-integration` parked until one post-threshold practical-
  navmesh descendant or one narrower replanning rebundling slice is
  documented strongly enough to emit without guessing

## 2026-03-16 control-plane delta (post-fixed-admission-threshold selection)

`loops/post-fixed-admission-threshold-selection/` cycle `C001` emitted one
concrete next practical-navmesh descendant after
`tra-star-waypoint-database-fixed-admission-threshold-v0`:
`specs/tra-star-waypoint-database-fixed-promotion-rule-v0/`.

Ranked practical-navmesh next move from this delta:
1. `tra-star-waypoint-database-fixed-promotion-rule-v0`
2. broader post-promotion waypoint-policy families (deferred)
3. broader cross-query cache-family bundles and mesh-repartitioning substrate
   work (deferred)

Why this outranks nearest alternatives now:
- smallest bounded reuse-first follow-on after the landed fixed-admission-
  threshold packet
- reuses the landed prepared substrate and current navmesh preprocess/query
  report surfaces
- keeps family rebundling and non-practical-navmesh branches deferred

## 2026-03-16 control-plane delta (fixed-promotion-rule landing)

`tra-star-waypoint-database-fixed-promotion-rule-v0` is now landed.

Next honest move from this baseline is to rerun `loops/grand-plan-integration/`
for one bounded cross-lane rerank, rather than guessing another direct
practical-navmesh descendant.

Defer stance unchanged:
- keep replanning rebundling deferred until a narrower concrete packet exists
- keep broader post-promotion practical-navmesh family buckets, hybrid waypoint
  bundles, and mesh-repartitioning deferred until selected by a later bounded
  loop

## 2026-03-16 control-plane delta (C021 post-fixed-promotion rerank)

`loops/grand-plan-integration/` cycle `C021` reranked after
`tra-star-waypoint-database-fixed-promotion-rule-v0` landed and closed
`blocked`.

Rerank result:
- practical-navmesh remains the leading immediate lane, but the next concrete
  post-promotion descendant is still unselected
- replanning remains deferred because the remaining work is still broader
  rebundling rather than one bounded packet

Smallest honest next move: keep `grand-plan-integration` parked until one
concrete post-promotion practical-navmesh descendant or one narrower
replanning rebundling slice becomes implementation-ready.

## 2026-03-16 control-plane delta (post-fixed-promotion selection)

`loops/post-fixed-promotion-selection/` cycle `C001` emitted one concrete next
practical-navmesh descendant after
`tra-star-waypoint-database-fixed-promotion-rule-v0`:
`specs/tra-star-waypoint-database-fixed-demotion-rule-v0/`.

Ranked practical-navmesh next move from this delta:
1. `tra-star-waypoint-database-fixed-demotion-rule-v0`
2. broader post-demotion waypoint-policy families (deferred)
3. broader cross-query cache-family bundles and mesh-repartitioning substrate
   work (deferred)

Why this outranks nearest alternatives now:
- smallest bounded reuse-first follow-on after the landed fixed-promotion-rule
  packet
- reuses the landed prepared substrate and current navmesh preprocess/query
  report surfaces
- keeps family rebundling and non-practical-navmesh branches deferred

## 2026-03-16 control-plane delta (fixed-demotion-rule landing)

`tra-star-waypoint-database-fixed-demotion-rule-v0` is now landed.

Next honest move from this baseline is to rerun `loops/grand-plan-integration/`
for one bounded cross-lane rerank, rather than guessing another direct
practical-navmesh descendant.

Defer stance unchanged:
- keep replanning rebundling deferred until a narrower concrete packet exists
- keep broader post-demotion practical-navmesh family buckets, hybrid waypoint
  bundles, and mesh-repartitioning deferred until selected by a later bounded
  loop

## 2026-03-16 control-plane delta (C022 post-fixed-demotion rerank)

`loops/grand-plan-integration/` cycle `C022` reranked after
`tra-star-waypoint-database-fixed-demotion-rule-v0` landed and closed
`blocked`.

Rerank result:
- practical-navmesh remains the leading immediate lane, but the next concrete
  post-demotion descendant is still unselected
- replanning remains deferred because the remaining work is still broader
  rebundling rather than one bounded packet

Smallest honest next move: keep `grand-plan-integration` parked until one
concrete post-demotion practical-navmesh descendant or one narrower replanning
rebundling slice becomes implementation-ready.

## 2026-03-16 control-plane delta (shared-result-surface selection)

`loops/replanning-result-surface-selection/` cycle `C001` emitted one concrete
replanning rebundling descendant:
`specs/interpolated-replanning-shared-result-surface-v0/`.

Chosen boundary:
- shared interpolated result/helper surface for already-landed `Found`,
  `PartialPath`, and `Fallback` outcomes across fixed-goal and moving-goal
  lanes
- no search-semantics changes

Why this outranks broader rebundling now:
- smallest reuse-first slice on the landed interpolated replanning substrate
- current fixed-goal and moving-goal consumers already duplicate the same
  path-bearing outcome folding
- avoids reopening practical-navmesh or broader replanning family bundles

## 2026-03-16 control-plane delta (shared-result-surface landing)

`interpolated-replanning-shared-result-surface-v0` is now landed.

Next honest move from this baseline is to rerun `loops/grand-plan-integration/`
for one bounded cross-lane rerank, rather than guessing another direct
replanning rebundling descendant.

Defer stance unchanged:
- keep broader post-helper replanning rebundling deferred until one concrete
  descendant is narrowed below family level
- keep broader post-demotion practical-navmesh policy families deferred until
  one concrete descendant is selected

## 2026-03-16 control-plane delta (policy-profile-v1 consolidation)

Program-level decision selected
`tra-star-waypoint-database-policy-profile-v1` as one bounded practical-
navmesh consolidation packet rather than reopening another narrowing loop.

Chosen boundary:
- stable waypoint-cache policy surface for prepared `TRA*`
- one explicit `V1` preset that consolidates the landed fixed admission
  threshold, fixed two-hit promotion rule, and fixed direct demotion rule
- canonical benchmark/report naming under
  `tra-star-waypoint-database-policy-profile-v1`
- no search-semantics changes and no alternate profile-family widening

Why this boundary is honest now:
- the fixed admission, fixed promotion, and fixed demotion descendants are
  already landed on one prepared `TRA*` waypoint-cache axis
- the remaining work for this packet is user-facing consolidation and naming,
  not another algorithm-family selection
- reusing the landed fixed-demotion behavior exposes one cohesive capability
  while keeping broader post-policy-profile families deferred

## 2026-03-16 control-plane delta (policy-profile-v1 landing)

`tra-star-waypoint-database-policy-profile-v1` is now landed.

Next honest move from this baseline is to rerun `loops/grand-plan-integration/`
for one bounded cross-lane rerank, rather than guessing another direct
practical-navmesh descendant.

Defer stance unchanged:
- keep broader post-policy-profile practical-navmesh family buckets, hybrid
  waypoint bundles, and mesh-repartitioning deferred until selected by a later
  bounded loop
- keep broader post-helper replanning rebundling deferred until one concrete
  descendant is selected

## 2026-03-16 control-plane delta (C024 post-policy-profile rerank)

`loops/grand-plan-integration/` cycle `C024` reranked after
`tra-star-waypoint-database-policy-profile-v1` landed and closed `blocked`.

Rerank result:
- practical-navmesh remains the leading immediate lane, but the next concrete
  post-policy-profile descendant is still unselected
- replanning remains deferred because the remaining work is still broader
  post-helper rebundling rather than one bounded packet

Smallest honest next move: keep `grand-plan-integration` parked until one
concrete post-policy-profile practical-navmesh descendant or one narrower
replanning rebundling slice becomes implementation-ready.

## 2026-03-16 control-plane delta (solver-portfolio-api productization)

Program-level decision selected `solver-portfolio-api-v0` as a bounded
productization packet rather than continuing micro-descendant narrowing.

Chosen boundary:
- thin recommendation facade over current repo-grounded best-current picks
- maps problem shape and family intent to existing public solver surfaces
- preserves the README watch guidance for interpolated `FieldDStar`
- no new universal solver abstraction and no algorithm implementation changes

Why this boundary is honest now:
- the repo already documents the current best-current picks in the README
- the recommended solver surfaces are already landed and public
- exposing one bounded recommendation API productizes that existing guidance
  without guessing the next family-level algorithm packet

## 2026-03-16 control-plane delta (solver-portfolio-api landing)

`solver-portfolio-api-v0` is now landed.

Next honest move from this baseline is to rerun `loops/grand-plan-integration/`
for one bounded cross-lane rerank, rather than guessing another direct packet.

Defer stance unchanged:
- keep broader post-policy-profile practical-navmesh family buckets deferred
  until one concrete descendant is selected
- keep broader post-helper replanning rebundling deferred until one concrete
  descendant is selected
- keep broader productization follow-ons deferred until one concrete user-
  facing packet is documented below family level

## 2026-03-16 control-plane delta (C025 post-solver-portfolio rerank)

`loops/grand-plan-integration/` cycle `C025` reranked after
`solver-portfolio-api-v0` landed and closed `blocked`.

Rerank result:
- the productization pivot consumed the one concrete user-facing
  recommendation packet
- practical-navmesh remains the leading algorithm lane, but the next concrete
  post-policy-profile descendant is still unselected
- replanning remains deferred because the remaining work is still broader
  post-helper rebundling rather than one bounded packet

Smallest honest next move: keep `grand-plan-integration` parked until one
concrete branch narrows below family level.

## 2026-03-16 control-plane delta (C026 post-solver-portfolio rerank)

`loops/grand-plan-integration/` cycle `C026` reranked from the latest
post-productization baseline and emitted
`solver-portfolio-integration-guide-v0`.

Why this outranks the still-parked algorithm branches now:
- `solver-portfolio-api-v0` already turns the current best-current picks into a
  recommendation surface
- the README already makes the split public API boundary explicit, which means
  the narrowest honest next user-facing gap is explaining how to apply those
  recommendations to the existing model-specific traits and builders
- practical-navmesh and replanning still remain family-level buckets rather
  than one concrete descendant

Chosen boundary:
- one canonical integration guide for applying `SolverPortfolio`
  recommendations to the current split public APIs
- recommendation-only productization with no runtime auto-dispatch and no new
  universal abstraction layer

Smallest honest next move: reserve `solver-portfolio-integration-guide-v0/T001`.

## 2026-03-16 control-plane delta (solver-portfolio-integration-guide landing)

`solver-portfolio-integration-guide-v0` is now landed.

Next honest move from this baseline is to rerun `loops/grand-plan-integration/`
for one bounded cross-lane rerank, rather than guessing another direct packet.

Defer stance unchanged:
- keep broader post-policy-profile practical-navmesh family buckets deferred
  until one concrete descendant is selected
- keep broader post-helper replanning rebundling deferred until one concrete
  descendant is selected
- keep broader productization follow-ons deferred until one concrete
  user-facing packet is documented below family level

## 2026-03-16 control-plane delta (C027 post-integration-guide rerank)

`loops/grand-plan-integration/` cycle `C027` reranked after
`solver-portfolio-integration-guide-v0` landed and closed `blocked`.

Rerank result:
- the productization pivot now has both a recommendation facade and a
  canonical integration guide, so the next productization follow-ons are
  broader families rather than one concrete packet
- practical-navmesh remains the leading algorithm lane, but the next concrete
  post-policy-profile descendant is still unselected
- replanning remains deferred because the remaining work is still broader
  post-helper rebundling rather than one bounded packet

Smallest honest next move: keep `grand-plan-integration` parked until one
concrete branch narrows below family level.

## 2026-03-16 control-plane delta (C028 post-integration-guide rerank)

`loops/grand-plan-integration/` cycle `C028` reranked from the same
post-integration-guide baseline at higher altitude and still closed `blocked`.

Broad re-evaluation result:
- the productization pivot now includes both a recommendation facade and a
  canonical integration guide, so any further ecosystem/productization work is
  still a broader family rather than one concrete bounded packet
- practical-navmesh remains narrowed only to broader post-policy-profile family
  buckets
- replanning remains narrowed only to broader post-helper rebundling families

Narrowest real decision still required: decide which surviving branch should
narrow next below family level, because none of the remaining ecosystem,
practical-navmesh, or replanning follow-ons is repo-grounded strongly enough
to emit honestly today.

## 2026-03-16 control-plane delta (post-solver-portfolio-catalog rerank)

`solver-portfolio-catalog-v0` is now landed.

The ecosystem/productization pivot now includes:
- `solver-portfolio-api-v0`
- `solver-portfolio-integration-guide-v0`
- `solver-portfolio-catalog-v0`

`loops/grand-plan-integration/` cycle `C029` reranked from this refreshed
baseline and closed `blocked`.

Rerank result:
- broader ecosystem/productization follow-ons still remain family-level rather
  than one concrete bounded packet
- practical-navmesh still narrows only to broader post-policy-profile family
  buckets
- replanning still narrows only to broader post-helper rebundling families

Smallest honest next move:
- keep `grand-plan-integration` parked until one surviving branch narrows below
  family level strongly enough to emit honestly

## 2026-03-16 control-plane delta (solver-portfolio-catalog-export landing)

`solver-portfolio-catalog-export-v0` is now landed.

The ecosystem/productization pivot now includes:
- `solver-portfolio-api-v0`
- `solver-portfolio-integration-guide-v0`
- `solver-portfolio-catalog-v0`
- `solver-portfolio-catalog-export-v0`

Next honest move from this baseline is to rerun `loops/grand-plan-integration/`
for one bounded cross-branch rerank, rather than guessing another direct
ecosystem packet.

Defer stance unchanged:
- keep broader post-policy-profile practical-navmesh family buckets deferred
  until one concrete descendant is selected
- keep broader post-helper replanning rebundling deferred until one concrete
  descendant is selected
- keep broader ecosystem/productization follow-ons deferred until one concrete
  user-facing packet is documented below family level

## 2026-03-16 control-plane delta (C030 post-solver-portfolio-catalog-export rerank)

`loops/grand-plan-integration/` cycle `C030` reranked after
`solver-portfolio-catalog-export-v0` landed and closed `blocked`.

Rerank result:
- the ecosystem/productization pivot consumed the next honest bounded export
  packet and now only broader productization families remain
- practical-navmesh remains narrowed only to broader post-policy-profile family
  buckets
- replanning remains narrowed only to broader post-helper rebundling families

Smallest honest next move:
- keep `grand-plan-integration` parked until one surviving branch narrows below
  family level strongly enough to emit honestly

## 2026-03-16 control-plane delta (interpolated-replanning-capture-catalog landing)

`interpolated-replanning-capture-catalog-v0` is now landed.

The replanning branch now includes one stable user-facing catalog over the
current interpolated capture/report matrix:
- fixed-goal foundation
- fixed-goal `FieldDStar`
- moving-goal foundation
- moving-goal `FieldDStar`
- partial-path foundation
- partial-path `FieldDStar`
- fallback foundation
- fallback `FieldDStar`

Next honest move from this baseline is to rerun `loops/grand-plan-integration/`
for one bounded cross-branch rerank, rather than guessing another direct
replanning packet.

Defer stance unchanged:
- keep broader replanning follow-ons deferred until one concrete packet is
  documented below family level
- keep broader post-policy-profile practical-navmesh follow-ons deferred until
  one concrete descendant is selected
- keep broader ecosystem/productization follow-ons deferred until one concrete
  packet is documented below family level

## 2026-03-16 control-plane delta (C031 post-interpolated-replanning-capture-catalog rerank)

`loops/grand-plan-integration/` cycle `C031` reranked after
`interpolated-replanning-capture-catalog-v0` landed and closed `blocked`.

Rerank result:
- the replanning branch consumed the next honest bounded catalog packet and now
  only broader replanning families remain
- practical-navmesh remains narrowed only to broader post-policy-profile family
  buckets
- ecosystem/productization remains narrowed only to broader family follow-ons

Smallest honest next move:
- keep `grand-plan-integration` parked until one surviving branch narrows below
  family level strongly enough to emit honestly

## 2026-03-16: `consumer-surface-index-v0` landed

`consumer-surface-index-v0` is now landed as the current ecosystem/productization discovery surface. It adds a stable consumer-facing index over the current recommended and productized packet set without introducing a new runtime dispatch layer or widening solver semantics.

The landed index currently covers:
- `solver-portfolio-api-v0`
- `solver-portfolio-integration-guide-v0`
- `solver-portfolio-catalog-v0`
- `solver-portfolio-catalog-export-v0`
- `interpolated-replanning-capture-catalog-v0`

Implementation and validation are grounded in `dev/condor-bench/src/consumer_surface_index.rs`, `dev/condor-bench/examples/capture_consumer_surface_index.rs`, `dev/condor-bench/tests/consumer_surface_index_v0.rs`, `docs/consumer-surface-index-v0.md`, and the canonical artifact `artifacts/catalogs/consumer-surface-index-v0.json`.

## 2026-03-16: `grand-plan-integration/C032` rerank

`grand-plan-integration/C032` reranked after `consumer-surface-index-v0` landed and closed `blocked`.

The rerank conclusion is:
- ecosystem/productization now has an honest discovery index over the currently landed consumer surfaces
- `practical-navmesh` still only narrows to broader post-policy-profile family buckets
- `replanning` still only narrows to broader follow-on families beyond the landed capture/report catalog

The smallest honest next move remains to keep `grand-plan-integration` parked until one surviving branch narrows below family level.

## 2026-03-17 control-plane delta (ecosystem-productization-selection C004 post-index recheck)

`loops/ecosystem-productization-selection/` cycle `C004` completed one higher-altitude
narrowing pass against the post-`consumer-surface-index-v0` ecosystem baseline.

Result:
- the ecosystem/productization lane already has a recommendation facade,
  integration guide, reusable catalog, canonical catalog export, and stable
  discovery index over the current consumer packet set
- `README.md` already routes users to the guide, replanning capture catalog,
  and discovery index, so the prior thin consolidation gap is already consumed
- any further ecosystem/productization follow-on would require inventing a new
  packaging, abstraction, or dispatch family rather than promoting one
  repo-grounded bounded packet

Smallest honest next move:
- keep `ecosystem-productization-selection` parked until one concrete
  post-index user-facing packet is documented below family level

## 2026-03-17 control-plane delta (public-readiness pivot setup)

A direct spec-setup pass adds `public-readiness` as a new top-level
productization pivot above the already-landed solver-portfolio, discovery, and
capture surfaces.

Why this pivot is now bounded:
- the repo already has stable user-facing recommendation, discovery, and
  capture surfaces in `README.md`, `src/lib.rs`, `src/solver_portfolio.rs`,
  `src/consumer_surface_index.rs`, and
  `src/replanning_capture_catalog.rs`
- the next external-adoption gaps are no longer algorithm descendants; they
  are public-readiness packaging steps around auditability, curation,
  quickstarts, benchmark transparency, stability signaling, and final release
  gating
- these steps can be emitted directly as bounded specs without reopening loop
  selection, because the dependency order is explicit and reuse-first

Ordered bounded substeps:
1. `public-surface-audit-v0`
   - inventory the current public crate-root, doc, example, and catalog
     surfaces into one canonical audit surface
2. `public-api-curation-v0`
   - turn the audit into one curated external entrypoint map across crate-root
     exports and README/API guidance
3. `quickstart-suite-v0`
   - provide the canonical runnable onboarding suite for the curated public
     entrypoints
4. `benchmark-scorecard-v0`
   - expose a public-facing scorecard for current benchmark/report coverage and
     known public benchmarking gaps
5. `stability-matrix-v0`
   - classify curated public surfaces by readiness and evidence without
     overstating watch-only lanes
6. `release-readiness-v0`
   - summarize the release gate across the audit, curation, quickstarts,
     benchmark scorecard, and stability matrix

Execution rule:
- run the branch in the ordered spec sequence above
- do not reopen research-descendant or algorithm-family work from this pivot
- next exact move is to reserve `public-surface-audit-v0/T001`

## 2026-03-17 control-plane delta (public-surface-audit landing)

`public-surface-audit-v0` is now landed.

It establishes one canonical audit baseline over the current external-facing:

- crate-root entrypoints
- direct solver entrypoints
- recommendation surfaces
- discovery surfaces
- capture/report surfaces

Implementation and validation are grounded in:

- `src/public_surface_audit.rs`
- `dev/condor-bench/examples/capture_public_surface_audit.rs`
- `tests/public_surface_audit_v0.rs`
- `docs/public-surface-audit-v0.md`
- `artifacts/catalogs/public-surface-audit-v0.json`

Next exact move from the `public-readiness` chain:

- reserve `public-api-curation-v0/T001`

## 2026-03-17 control-plane delta (public-api-curation landing)

`public-api-curation-v0` is now landed.

It curates the audit into the curated entrypoint map:

- `docs/public-api-curation-v0.md` names the primary imports by problem model, the supporting recommendation/discovery/capture surfaces, and the non-goals that preserve the split public API shape.
- `README.md` now summarizes that curated map and points to the solver-portfolio guidance, the discovery index, the interpolated replanning capture catalog, and the audit baseline.
- `tests/public_api_curation_v0.rs` compiles the curated exports so the compiler proves they remain reachable.

Next exact move from the `public-readiness` chain:

- reserve `quickstart-suite-v0/T001`

## 2026-03-17 control-plane delta (quickstart suite landing)

`quickstart-suite-v0` is now landed.

It glues the curated entrypoints into the onboarding flow:

- `docs/quickstart-suite-v0.md` narrates the solver selection, grid, polygonal, repeated polygon, and navmesh steps plus the watch-only note for `FieldDStar`.
- `examples/quickstart_suite.rs` runs the same quickstart sequence so you can inspect each step's output.
- `tests/quickstart_suite_v0.rs` exercises the documented imports and search paths as a smoke validation.

Next exact move from the `public-readiness` chain:

- reserve `benchmark-scorecard-v0/T001`

## 2026-03-17 control-plane delta (benchmark scorecard landing)

`benchmark-scorecard-v0` is now landed.

It exposes the public coverage map:

- `docs/benchmark-scorecard-v0.md` narrates the coverage table, the interpretation rules for `covered`, `capture-only`, and `gap`, and the lack of benchmark ranking semantics.
- `dev/condor-bench/examples/capture_benchmark_scorecard.rs` writes the same list to `artifacts/catalogs/benchmark-scorecard-v0.json` for tooling and transparency.
- `tests/benchmark_scorecard_v0.rs` proves the row set, navmesh artifact, and explicit gap notes remain stable.

Next exact move from the `public-readiness` chain:

- reserve `stability-matrix-v0/T001`

## 2026-03-17 control-plane delta (stability matrix landing)

`stability-matrix-v0` is now landed.

It makes the readiness story explicit:

-- `docs/stability-matrix-v0.md` captures the stable, watch-only, and supporting classes and guides how to interpret the evidence.
- `dev/condor-bench/examples/capture_stability_matrix.rs` emits `artifacts/catalogs/stability-matrix-v0.json` with the same matrix for tooling.
-- `tests/stability_matrix_v0.rs` proves the classifications stay stable and watch-only rows document notes.

## 2026-03-17 control-plane delta (release readiness landing)

`release-readiness-v0` is now landed as the final public-readiness gate.

Implementation and validation are grounded in:

-- `docs/release-readiness-v0.md` describing the release gate table and manual pre-release checklist.
- `dev/condor-bench/examples/capture_release_readiness.rs` emitting `artifacts/catalogs/release-readiness-v0.json` per the public-readiness snapshot.
- `dev/condor-bench/tests/release_readiness_v0.rs` proving the gate count, doc references, artifact routing, and manual-checklist status remain stable.

The `public-readiness` chain is complete; wait for the next loop rerank or research-driven packet before opening another bounded branch.

## 2026-03-17 control-plane delta (future roadmap setup)

With `public-readiness` complete, the next Condor wave should optimize for
broader benchmark coverage, stronger interactive tooling, and higher-leverage
new problem families rather than another micro-descendant chain.

This roadmap is grounded in external ecosystem signals that fit Condor's
current shape:

- community benchmark suites remain the strongest shared evaluation substrate,
  especially Moving AI and the cross-representation Iron Harvest benchmark
- modern Rust TUI tooling is mature enough for a serious `condor lab` workflow
- preprocessing-heavy static-grid methods remain a high-value differentiation
  gap, especially subgoal, hierarchical, and path-database styles
- MAPF is a mature benchmarked frontier with a clear problem model and shared
  datasets
- dynamic navmesh updates and real-time replanning remain a strategically
  strong extension of the current exact/practical navmesh lane
- public benchmark tracking now offers more value than producing more raw
  artifact volume alone

The emitted bounded order for the next roadmap wave is:

1. `07-community-benchmark-atlas-v0`
2. `08-condor-lab-tui-v0`
3. `09-preprocessed-grid-foundation-v0`
4. `10-mapf-foundation-v0`
5. `11-dynamic-navmesh-update-foundation-v0`
6. `12-benchmark-progress-tracker-v0`

Why this order:

- `07-community-benchmark-atlas-v0` strengthens Condor's benchmark identity
  immediately and creates shared substrate for later solver and tracker work.
- `08-condor-lab-tui-v0` productizes the current public surfaces into one
  interactive research and debugging workspace.
- `09-preprocessed-grid-foundation-v0` opens the highest-value static-grid
  acceleration lane without prematurely selecting one algorithm family.
- `10-mapf-foundation-v0` establishes a new major problem model only after the
  benchmark story is widened and the single-agent surface is easier to inspect.
- `11-dynamic-navmesh-update-foundation-v0` turns the current navmesh lane
  toward live updates and replanning instead of narrower cache-policy leaves.
- `12-benchmark-progress-tracker-v0` is best staged after the widened atlas
  and new lanes have a clearer set of externally relevant benchmark surfaces to
  summarize.

This roadmap intentionally defers:

- further practical-navmesh micro-policy descendants
- further narrow replanning descendants without a clearer public-facing use
  case
- broader packaging abstraction work that does not strengthen datasets, tooling,
  or new solver families

The new execution-ready packets are emitted under `specs/07-` through
`specs/12-` and are now the concrete next branch after the completed
`public-readiness` chain.
