# Loop Ledger -- waypoint-database-selection

Meta:
- Loop: waypoint-database-selection -- waypoint-database policy narrowing after `tra-star-portal-transition-cache-v0`
- Kind: explore
- Status: completed
- Mutable surfaces:
  - `loops/waypoint-database-selection/`
  - `specs/`
- Resource locks:
  - `spec:tra-star-waypoint-database-static-v0`

## Current baseline

- `field-d-star-v0` stays deferred on float/interpolated replanning widening.
- Practical-navmesh lane has landed:
  - `channel-search-v0`
  - `ta-star-v0`
  - `prepared-navmesh-foundation-v0`
  - `tra-star-v0`
  - `tra-star-portal-transition-cache-v0`
- `post-tra-star-selection/C002` closed `blocked` on one unresolved
  waypoint-database construction/invalidation policy gap.

## Best known result

- C001 emitted `specs/tra-star-waypoint-database-static-v0/`.

## Active hypothesis

- Confirmed: one concrete reuse-first waypoint-database policy can now be
  emitted honestly without reopening cache-family bundles or substrate-changing
  mesh-repartitioning work.

## In Flight

- None.

## Blocked

- None.

## Next cycle

- No follow-on cycle required in this loop.
- Recommended next action: reserve `tra-star-waypoint-database-static-v0/T001`.

## Spec candidates

- Selected and emitted:
  - `tra-star-waypoint-database-static-v0`
    - construction policy: deterministic static waypoint database derived from
      prepared portal connectivity at prepare-time
    - invalidation policy: full database replacement only when the prepared
      navmesh artifact is rebuilt
- Deferred nearest waypoint-policy alternatives:
  - lazy query-time waypoint insertion and memoization variants
  - adaptive eviction or multi-tier waypoint cache policies
  - hybrid waypoint plus broader cache-family bundles

## Notes

- Candidate comparison remained restricted to waypoint-database variants that
  reuse landed prepared substrate and current navmesh preprocess/query
  benchmark-report surfaces.
- Keep deferred:
  - cross-query cache-family rebundling beyond this one waypoint policy packet
  - mesh-repartitioning and other substrate-changing practical-navmesh work
  - dynamic-navmesh update handling
