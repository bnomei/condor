# Design -- tra-star-waypoint-database-policy-profile-v1

## Summary

Implement one bounded stable waypoint-cache policy surface for prepared
`TRA*` with one explicit `V1` preset that consolidates the landed fixed
admission threshold, fixed promotion rule, and fixed demotion rule.

## Why this packet now

- The control plane already landed the fixed admission, fixed promotion, and
  fixed demotion descendants on one prepared `TRA*` waypoint-cache axis.
- The program-level decision selects a bounded consolidation packet rather than
  reopening family-level post-demotion selection.
- A stable policy-profile surface is the smallest honest user-facing slice that
  makes the landed cache behavior cohesive without changing algorithm
  semantics.

## Planned shape

- Add one public `TRAStarWaypointDatabasePolicyProfile` preset enum with a
  single `V1` value.
- Add one public `TRAStarWaypointDatabasePolicyProfileBuilder` and one public
  prepared map surface named
  `PreparedTRAStarWaypointDatabasePolicyProfile`.
- Implement the `V1` preset as a thin reuse-first wrapper over the landed
  fixed-demotion prepared map rather than reworking search behavior.
- Expose canonical benchmark/report naming under
  `tra-star-waypoint-database-policy-profile-v1`.

## Semantics

- Preserve invalid/no-path/query endpoint semantics.
- Preserve walkable output path guarantees.
- Preserve the landed fixed admission threshold of `2.5`.
- Preserve the landed fixed promotion requirement of `2` probation hits before
  promotion into the protected segment.
- Preserve the landed direct protected demotion rule by reusing the existing
  fixed-demotion prepared map under the stable profile wrapper.
- Do not widen public tuning knobs beyond selecting the explicit `V1` preset.

## Explicit defers

- alternate profile presets or profile-selection families
- alternate admission, promotion, or demotion policy families
- alternate scored/cost-aware waypoint formulas beyond the landed fixed formula
- broader multi-tier policy families and family rebundling
- hybrid waypoint-plus-bundle packets
- mesh-repartitioning and broad family rebundling
- non-practical-navmesh branches including replanning rebundling
