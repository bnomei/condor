# Loop Ledger -- post-two-tier-lru-selection

Meta:
- Loop: post-two-tier-lru-selection -- post-`tra-star-waypoint-database-two-tier-lru-v0` practical-navmesh descendant narrowing
- Kind: explore
- Status: completed
- Mutable surfaces:
  - `loops/post-two-tier-lru-selection/`
  - `specs/index.md` (emit-spec only)
  - `specs/_handoff.md`
  - `loops/_handoff.md`
  - `docs/grand-plan-v1.md` (emit-spec + rerank-change only)
  - `specs/` (exactly one new `specs/<id>/` on emit-spec)
- Resource locks:
  - `spec:tra-star-waypoint-database-cost-aware-eviction-v0`

## Current baseline

- `tra-star-waypoint-database-two-tier-lru-v0` is landed.
- `grand-plan-integration/C009` is blocked on one unresolved post-two-tier-LRU
  practical-navmesh descendant selection gap.
- Allowed comparison is restricted to reuse-first practical-navmesh variants.

## Best known result

- `C001` emitted `specs/tra-star-waypoint-database-cost-aware-eviction-v0/`.

## Latest cycle result

- `C001` completed with `emit-spec`.
- Selected one concrete descendant: deterministic fixed-formula cost-aware
  waypoint eviction for prepared `TRA*`.

## Active hypothesis

- A bounded cost-aware waypoint eviction packet outranks broader policy-family
  alternatives because it adds one concrete policy slice after two-tier LRU
  while preserving existing prepared substrate and benchmark/report surfaces.

## In Flight

- None.

## Blocked

- None.

## Next cycle

- No additional cycle required in this loop.
- Recommended next action: reserve
  `specs/tra-star-waypoint-database-cost-aware-eviction-v0/tasks.md` `T001`.

## Spec candidates

- Selected:
  - `tra-star-waypoint-database-cost-aware-eviction-v0`
- Deferred nearest alternatives:
  - broader scored/cost-aware policy families beyond one fixed formula packet
  - broader multi-tier waypoint-policy families beyond bounded descendants
  - hybrid waypoint-plus-bundle packets
  - mesh-repartitioning substrate work

## Notes

- Comparison stayed constrained to reuse-first practical-navmesh descendants on
  landed prepared substrate and current navmesh preprocess/query benchmark-
  report surfaces.
