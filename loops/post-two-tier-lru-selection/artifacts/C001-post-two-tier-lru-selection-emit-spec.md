# C001 -- post-two-tier-LRU practical-navmesh selection (emit-spec)

## Outcome

- Status: `emit-spec`
- Emitted packet: `specs/tra-star-waypoint-database-cost-aware-eviction-v0/`
- First task: `T001`

## Ranked comparison (reuse-first variants only)

1. `tra-star-waypoint-database-cost-aware-eviction-v0` (selected)
2. broader scored/cost-aware policy families beyond one fixed formula packet
   (deferred)
3. broader multi-tier waypoint-policy families beyond bounded descendants
   (deferred)
4. hybrid waypoint plus broader cache-family bundles (deferred)

## Why the selected descendant is smallest and honest now

- It stays on the landed prepared substrate and existing navmesh preprocess/
  query benchmark-report surfaces.
- It adds one bounded policy slice after two-tier LRU: deterministic
  fixed-formula cost-aware eviction priority using existing query-local signals
  and recency state.
- It avoids reopening disallowed branches (`field-d-star`, cross-family
  bundles, mesh-repartitioning).

## Explicit defers

- broader scored/cost-aware waypoint-policy families beyond this fixed formula
- broader multi-tier policy families and family rebundling
- hybrid waypoint plus broader cache-family bundles
- mesh-repartitioning and other substrate-changing practical-navmesh work
- non-practical-navmesh lanes, including `field-d-star-v0`
