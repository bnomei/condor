# C001 -- post-cost-aware practical-navmesh selection (blocked)

## Outcome

- Status: `blocked`
- Emitted packet: none

## Ranked comparison (reuse-first variants only)

1. broader scored/cost-aware policy families beyond one fixed formula packet
   (still under-narrowed)
2. broader multi-tier waypoint-policy families beyond bounded descendants
   (still under-narrowed)
3. hybrid waypoint plus broader cache-family bundles (deferred)

## Why no selected descendant is honest now

- The repo evidence after `tra-star-waypoint-database-cost-aware-eviction-v0`
  still names only family-level post-cost-aware follow-ons.
- No concrete next policy slice is documented strongly enough to emit one new
  bounded spec without inventing a packet.
- It avoids reopening disallowed branches (`field-d-star`, cross-family
  bundles, mesh-repartitioning).

## Explicit defers

- broader scored/cost-aware waypoint-policy families beyond this fixed formula
- broader multi-tier policy families and family rebundling
- hybrid waypoint plus broader cache-family bundles
- mesh-repartitioning and other substrate-changing practical-navmesh work
- non-practical-navmesh lanes, including `field-d-star-v0`
