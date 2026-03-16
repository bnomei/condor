# Design -- tra-star-waypoint-database-fixed-promotion-rule-v0

## Summary

Implement one bounded deterministic fixed promotion rule descendant for
prepared `TRA*` after the landed fixed-admission-threshold packet.

## Why this packet now

- The control plane now explicitly narrows the remaining practical-navmesh
  ambiguity below the fixed-admission-threshold packet to promotion policy.
- The user-selected fixed-promotion-rule slice is the smallest concrete
  descendant inside that surface.
- The landed fixed-admission-threshold packet already isolates the retained
  cache to wider `3.0`-length starter portals, so a deterministic two-hit
  promotion rule is concrete and testable on current surfaces without widening
  the public contract.

## Planned shape

- Reuse the landed segmented probation/protected cache shape and deterministic
  cost-aware eviction scoring from
  `PreparedTRAStarWaypointDatabaseCostAwareEviction`.
- Preserve the landed fixed admission threshold of `2.5` before new waypoint
  entries are inserted into the retained cache.
- Add one fixed promotion rule on top of admitted entries: promote from
  probation to protected only after the second probation cache hit.
- Keep the promotion requirement fixed at `2` in this packet; do not add
  runtime tuning or adaptive controls.

## Semantics

- Preserve invalid/no-path/query endpoint semantics.
- Preserve walkable output path guarantees.
- Preserve fallback query behavior by returning the current portal midpoint even
  when a candidate is below threshold and therefore not retained.
- Preserve fixed-threshold admission while delaying protection until the second
  repeated probation hit.

## Explicit defers

- alternate fixed-promotion or adaptive promotion-policy families
- alternate fixed-threshold or adaptive admission-policy families
- alternate scored/cost-aware waypoint formulas beyond the landed fixed formula
- broader multi-tier policy families and family rebundling
- hybrid waypoint-plus-bundle packets
- mesh-repartitioning and broad family rebundling
- non-practical-navmesh branches including replanning rebundling
