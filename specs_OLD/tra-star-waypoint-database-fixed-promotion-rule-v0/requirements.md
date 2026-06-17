# Requirements -- tra-star-waypoint-database-fixed-promotion-rule-v0

## Scope

This packet defines one bounded post-threshold practical-navmesh descendant:
deterministic fixed promotion rule from probation to protected for prepared
`TRA*` waypoint retention, reusing the landed fixed-admission threshold,
segmented cost-aware cache shape, and current navmesh preprocess/query
benchmark-report surfaces.

## Requirements

- R001: WHEN a caller executes repeated queries on prepared static navmesh THE
  SYSTEM SHALL support one bounded deterministic fixed promotion rule for
  prepared `TRA*` waypoint retention after the landed fixed-admission
  threshold descendant.
- R002: WHEN waypoint entries are considered for promotion THE SYSTEM SHALL
  derive candidates from existing prepared portal/connectivity surfaces and
  SHALL NOT redefine navmesh geometry or public contracts.
- R003: WHEN the descendant handles queries THE SYSTEM SHALL preserve existing
  deterministic invalid-start, invalid-goal, and no-path semantics exposed by
  `Navmesh`, `PreparedNavmesh`, and current `TRA*` descendants.
- R004: WHEN a path is returned THE SYSTEM SHALL emit a walkable polyline whose
  first and last vertices equal query start and goal.
- R005: WHEN capacity pressure or promotion decisions occur THE SYSTEM SHALL
  retain the landed segmented cost-aware cache shape, SHALL keep the landed
  fixed admission threshold, SHALL promote admitted entries only after one
  deterministic fixed number of probation hits, and SHALL NOT introduce
  adaptive promotion controls, alternate promotion thresholds, or broader
  retention-family rebundling.
- R006: WHEN benchmark/report capture is enabled THE SYSTEM SHALL support
  bounded preprocess/query evidence capture on the existing navmesh benchmark
  pack and report schema.
- R007: WHILE implementing this packet THE SYSTEM SHALL explicitly defer
  alternate promotion-rule families, alternate admission thresholds, alternate
  scored/cost-aware formulas, broader multi-tier waypoint-policy families,
  hybrid waypoint-plus-bundle packets, mesh-repartitioning substrate work,
  cross-family rebundling, and non-practical-navmesh branches.
