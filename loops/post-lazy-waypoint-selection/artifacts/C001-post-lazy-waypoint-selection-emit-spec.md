# C001 -- post-lazy-waypoint selection (emit-spec)

## Outcome

- Status: `emit-spec`
- Emitted packet: `specs/tra-star-waypoint-database-adaptive-lru-v0/`
- First task: `T001`

## Ranked comparison (reuse-first practical-navmesh only)

1. `tra-star-waypoint-database-adaptive-lru-v0` (selected)
2. multi-tier adaptive waypoint policy variants (deferred)
3. scored/cost-aware eviction policy variants (deferred)
4. hybrid waypoint-plus-bundle packets (deferred)

## Why selected now

- Smallest bounded post-lazy-query follow-on that adds one concrete
  cross-query reuse policy.
- Reuses landed prepared substrate and existing navmesh preprocess/query
  benchmark-report surfaces.
- Avoids disallowed branches (`field-d-star`, cross-family bundles,
  mesh-repartitioning).

## Explicit defers

- multi-tier waypoint policy families
- scored/cost-aware adaptive eviction families
- hybrid waypoint-plus-bundle packets
- mesh-repartitioning and broad family rebundling
- non-practical-navmesh branches including `field-d-star-v0`
