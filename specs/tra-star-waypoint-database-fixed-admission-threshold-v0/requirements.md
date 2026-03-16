# Requirements -- tra-star-waypoint-database-fixed-admission-threshold-v0

## Scope

This packet defines one bounded post-cost-aware practical-navmesh descendant:
deterministic fixed admission threshold for prepared `TRA*` waypoint retention,
reusing the landed segmented cost-aware cache shape and current navmesh
preprocess/query benchmark-report surfaces.

## Requirements

- R001: WHEN a caller executes repeated queries on prepared static navmesh THE
  SYSTEM SHALL support one bounded deterministic fixed admission threshold
  policy for prepared `TRA*` waypoint retention.
- R002: WHEN waypoint entries are considered for admission THE SYSTEM SHALL
  derive candidates from existing prepared portal/connectivity surfaces and
  SHALL NOT redefine navmesh geometry or public contracts.
- R003: WHEN the descendant handles queries THE SYSTEM SHALL preserve existing
  deterministic invalid-start, invalid-goal, and no-path semantics exposed by
  `Navmesh`, `PreparedNavmesh`, and current `TRA*` descendants.
- R004: WHEN a path is returned THE SYSTEM SHALL emit a walkable polyline whose
  first and last vertices equal query start and goal.
- R005: WHEN capacity pressure or admission decisions occur THE SYSTEM SHALL
  retain the landed segmented cost-aware cache shape, SHALL admit entries only
  when one deterministic fixed cost signal meets one fixed threshold, and
  SHALL NOT introduce threshold tuning matrices, adaptive admission controls,
  or broader retention-family rebundling.
- R006: WHEN benchmark/report capture is enabled THE SYSTEM SHALL support
  bounded preprocess/query evidence capture on the existing navmesh benchmark
  pack and report schema.
- R007: WHILE implementing this packet THE SYSTEM SHALL explicitly defer
  alternate admission-threshold families, alternate scored/cost-aware formulas,
  broader multi-tier waypoint-policy families, hybrid waypoint-plus-bundle
  packets, mesh-repartitioning substrate work, cross-family rebundling, and
  non-practical-navmesh branches.
