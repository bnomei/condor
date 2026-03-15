# Loop Ledger -- post-adaptive-lru-selection

Meta:
- Loop: post-adaptive-lru-selection -- post-`tra-star-waypoint-database-adaptive-lru-v0` practical-navmesh descendant narrowing
- Kind: explore
- Status: completed
- Mutable surfaces:
  - `loops/post-adaptive-lru-selection/`
  - `specs/index.md` (emit-spec only)
  - `specs/_handoff.md`
  - `loops/_handoff.md`
  - `docs/grand-plan-v1.md` (emit-spec + rerank-change only)
  - `specs/` (exactly one new `specs/<id>/` on emit-spec)
- Resource locks:
  - `spec:tra-star-waypoint-database-two-tier-lru-v0`

## Current baseline

- `tra-star-waypoint-database-adaptive-lru-v0` is landed.
- `grand-plan-integration/C008` is blocked on one unresolved post-adaptive-LRU
  practical-navmesh descendant selection gap.
- Allowed comparison is restricted to reuse-first practical-navmesh variants.

## Best known result

- `C001` emitted `specs/tra-star-waypoint-database-two-tier-lru-v0/`.

## Latest cycle result

- `C001` completed with `emit-spec`.
- Selected one concrete descendant: fixed-capacity two-tier segmented-LRU
  waypoint retention for prepared `TRA*`.

## Active hypothesis

- A bounded two-tier segmented-LRU waypoint policy outranks scored or bundled
  alternatives because it adds one concrete post-adaptive-LRU policy slice
  while preserving existing prepared substrate and benchmark/report surfaces.

## In Flight

- None.

## Blocked

- None.

## Next cycle

- No additional cycle required in this loop.
- Recommended next action: reserve
  `specs/tra-star-waypoint-database-two-tier-lru-v0/tasks.md` `T001`.

## Spec candidates

- Selected:
  - `tra-star-waypoint-database-two-tier-lru-v0`
- Deferred nearest alternatives:
  - scored/cost-aware waypoint eviction policy variants
  - broader multi-tier waypoint-policy families beyond one fixed two-tier shape
  - hybrid waypoint-plus-bundle packets
  - mesh-repartitioning substrate work

## Notes

- Comparison stayed constrained to reuse-first practical-navmesh descendants on
  landed prepared substrate and current navmesh preprocess/query benchmark-
  report surfaces.
