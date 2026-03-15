# C001 -- post-waypoint practical-navmesh selection (emit-spec)

## Outcome

- Status: `emit-spec`
- Emitted packet: `specs/tra-star-waypoint-database-lazy-query-v0/`
- First task: `T001`

## Ranked comparison (reuse-first variants only)

1. `tra-star-waypoint-database-lazy-query-v0` (selected)
2. adaptive eviction or multi-tier waypoint policy variants (deferred)
3. hybrid waypoint plus broader cache-family bundles (deferred)

## Why the selected descendant is smallest and honest now

- It stays on the landed prepared substrate and existing navmesh preprocess/
  query benchmark-report surfaces.
- It adds one bounded behavior slice: query-local lazy waypoint insertion at
  query time, without introducing broader runtime policy families.
- It avoids reopening disallowed branches (`FieldDStar`, cross-family bundles,
  mesh-repartitioning).

## Explicit defers

- adaptive eviction or multi-tier waypoint policy families
- hybrid waypoint plus broader cache-family bundles
- mesh-repartitioning and other substrate-changing practical-navmesh work
- non-practical-navmesh lanes, including `field-d-star-v0`
