# Design -- tra-star-waypoint-database-fixed-demotion-rule-v0

## Summary

Implement one bounded deterministic fixed demotion rule descendant for
prepared `TRA*` after the landed fixed-promotion-rule packet.

## Why this packet now

- The control plane now explicitly narrows the remaining practical-navmesh
  ambiguity below the fixed-promotion-rule packet to demotion policy.
- The user-selected fixed-demotion-rule slice is the smallest concrete
  descendant inside that surface.
- The landed fixed-promotion-rule packet already isolates one deterministic
  thresholded probation/protected cache shape, so a deterministic direct-
  eviction overflow rule is concrete and testable on current surfaces without
  widening the public contract.

## Planned shape

- Reuse the landed segmented probation/protected cache shape and deterministic
  cost-aware eviction scoring from
  `PreparedTRAStarWaypointDatabaseCostAwareEviction`.
- Preserve the landed fixed admission threshold of `2.5` before new waypoint
  entries are inserted into the retained cache.
- Preserve the landed fixed promotion requirement of `2` probation hits before
  promotion into the protected segment.
- Add one fixed demotion rule on top of protected overflow: evict the
  least-recently-used protected entry directly instead of returning it to
  probation.

## Semantics

- Preserve invalid/no-path/query endpoint semantics.
- Preserve walkable output path guarantees.
- Preserve fallback query behavior by returning the current portal midpoint even
  when a candidate is below threshold and therefore not retained.
- Preserve fixed-threshold admission and fixed two-hit promotion while making
  protected overflow direct-eviction instead of probation reentry.

## Explicit defers

- alternate fixed-demotion or adaptive demotion-policy families
- alternate fixed-promotion or adaptive promotion-policy families
- alternate fixed-threshold or adaptive admission-policy families
- alternate scored/cost-aware waypoint formulas beyond the landed fixed formula
- broader multi-tier policy families and family rebundling
- hybrid waypoint-plus-bundle packets
- mesh-repartitioning and broad family rebundling
- non-practical-navmesh branches including replanning rebundling
