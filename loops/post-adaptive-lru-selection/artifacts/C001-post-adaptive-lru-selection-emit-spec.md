# C001 -- post-adaptive-LRU practical-navmesh selection (emit-spec)

## Outcome

- Status: `emit-spec`
- Emitted packet: `specs/tra-star-waypoint-database-two-tier-lru-v0/`
- First task: `T001`

## Ranked comparison (reuse-first variants only)

1. `tra-star-waypoint-database-two-tier-lru-v0` (selected)
2. scored/cost-aware waypoint eviction policy variants (deferred)
3. broader multi-tier waypoint-policy families beyond one fixed two-tier shape
   (deferred)
4. hybrid waypoint plus broader cache-family bundles (deferred)

## Why the selected descendant is smallest and honest now

- It stays on the landed prepared substrate and existing navmesh preprocess/
  query benchmark-report surfaces.
- It adds one bounded policy slice after adaptive-LRU: fixed-capacity,
  segmented two-tier recency retention (`probation` + `protected`) with
  deterministic transitions.
- It avoids reopening disallowed branches (`field-d-star`, cross-family
  bundles, mesh-repartitioning).

## Explicit defers

- scored/cost-aware waypoint eviction policy families
- broader multi-tier policy families beyond this one fixed two-tier shape
- hybrid waypoint plus broader cache-family bundles
- mesh-repartitioning and other substrate-changing practical-navmesh work
- non-practical-navmesh lanes, including `field-d-star-v0`
