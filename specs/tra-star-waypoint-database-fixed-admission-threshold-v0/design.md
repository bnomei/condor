# Design -- tra-star-waypoint-database-fixed-admission-threshold-v0

## Summary

Implement one bounded deterministic fixed admission threshold descendant for
prepared `TRA*` after the landed cost-aware eviction packet.

## Why this packet now

- The control plane now explicitly narrows the remaining practical-navmesh
  ambiguity to admission/retention.
- The user-selected fixed-admission-threshold slice is the smallest concrete
  descendant inside that surface.
- The repo's starter navmesh fixtures already distinguish `2.0`-length and
  `3.0`-length portal segments, so a fixed threshold of `2.5` is concrete and
  testable without widening the public contract.

## Planned shape

- Reuse the landed segmented probation/protected cache shape and deterministic
  cost-aware eviction scoring from
  `PreparedTRAStarWaypointDatabaseCostAwareEviction`.
- Add one fixed admission threshold on the existing portal-segment cost signal
  before new waypoint entries are inserted into the retained cache.
- Keep the threshold fixed at `2.5` in this packet; do not add runtime tuning
  or adaptive controls.

## Semantics

- Preserve invalid/no-path/query endpoint semantics.
- Preserve walkable output path guarantees.
- Preserve fallback query behavior by returning the current portal midpoint even
  when a candidate is below threshold and therefore not retained.

## Explicit defers

- alternate fixed-threshold or adaptive admission-policy families
- alternate scored/cost-aware waypoint formulas beyond the landed fixed formula
- broader multi-tier policy families and family rebundling
- hybrid waypoint-plus-bundle packets
- mesh-repartitioning and broad family rebundling
- non-practical-navmesh branches including replanning rebundling
