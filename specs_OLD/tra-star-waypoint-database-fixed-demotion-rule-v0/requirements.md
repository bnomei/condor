# Requirements -- tra-star-waypoint-database-fixed-demotion-rule-v0

## Scope

This packet defines one bounded post-promotion practical-navmesh descendant:
deterministic fixed demotion rule for protected overflow pressure in prepared
`TRA*` waypoint retention, reusing the landed fixed admission threshold, fixed
promotion rule, segmented cost-aware cache shape, and current navmesh
preprocess/query benchmark-report surfaces.

## Requirements

- R001: WHEN a caller executes repeated queries on prepared static navmesh THE
  SYSTEM SHALL support one bounded deterministic fixed demotion rule for
  protected overflow pressure in prepared `TRA*` waypoint retention after the
  landed fixed-promotion-rule descendant.
- R002: WHEN waypoint entries are considered for demotion THE SYSTEM SHALL
  derive candidates from existing prepared portal/connectivity surfaces and
  SHALL NOT redefine navmesh geometry or public contracts.
- R003: WHEN the descendant handles queries THE SYSTEM SHALL preserve existing
  deterministic invalid-start, invalid-goal, and no-path semantics exposed by
  `Navmesh`, `PreparedNavmesh`, and current `TRA*` descendants.
- R004: WHEN a path is returned THE SYSTEM SHALL emit a walkable polyline whose
  first and last vertices equal query start and goal.
- R005: WHEN protected-segment pressure occurs THE SYSTEM SHALL retain the
  landed segmented cost-aware cache shape, SHALL keep the landed fixed
  admission threshold and fixed two-hit promotion rule, SHALL apply one
  deterministic fixed demotion rule to least-recently-used protected entries,
  and SHALL NOT introduce adaptive demotion controls, alternate demotion
  thresholds, or broader retention-family rebundling.
- R006: WHEN benchmark/report capture is enabled THE SYSTEM SHALL support
  bounded preprocess/query evidence capture on the existing navmesh benchmark
  pack and report schema.
- R007: WHILE implementing this packet THE SYSTEM SHALL explicitly defer
  alternate demotion-rule families, alternate promotion-rule families,
  alternate admission thresholds, alternate scored/cost-aware formulas,
  broader multi-tier waypoint-policy families, hybrid waypoint-plus-bundle
  packets, mesh-repartitioning substrate work, cross-family rebundling, and
  non-practical-navmesh branches.
