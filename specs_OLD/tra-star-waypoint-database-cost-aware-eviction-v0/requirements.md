# Requirements -- tra-star-waypoint-database-cost-aware-eviction-v0

## Scope

This packet defines one bounded post-two-tier-LRU practical-navmesh
descendant: deterministic fixed-formula cost-aware waypoint eviction for
prepared `TRA*`, reusing the landed prepared substrate and current navmesh
preprocess/query benchmark-report surfaces.

## Requirements

- R001: WHEN a caller executes repeated queries on prepared static navmesh THE
  SYSTEM SHALL support one bounded deterministic fixed-formula cost-aware
  waypoint eviction policy for prepared `TRA*`.
- R002: WHEN waypoint entries are scored, retained, or evicted THE SYSTEM SHALL
  derive and validate entries from existing prepared portal/connectivity
  surfaces and SHALL NOT redefine navmesh geometry or public contracts.
- R003: WHEN the descendant handles queries THE SYSTEM SHALL preserve existing
  deterministic invalid-start, invalid-goal, and no-path semantics exposed by
  `Navmesh`, `PreparedNavmesh`, and current `TRA*` descendants.
- R004: WHEN a path is returned THE SYSTEM SHALL emit a walkable polyline whose
  first and last vertices equal query start and goal.
- R005: WHEN capacity pressure occurs THE SYSTEM SHALL apply one deterministic
  fixed-formula eviction priority combining existing recency state with one
  bounded cost-aware signal and SHALL NOT introduce family-level parameter
  bundles or multi-formula tuning controls.
- R006: WHEN benchmark/report capture is enabled THE SYSTEM SHALL support
  bounded preprocess/query evidence capture on the existing navmesh benchmark
  pack and report schema.
- R007: WHILE implementing this packet THE SYSTEM SHALL explicitly defer broader
  scored/cost-aware policy families beyond this fixed formula, broader multi-
  tier policy families, hybrid waypoint-plus-bundle packets,
  mesh-repartitioning substrate work, cross-family rebundling, and
  non-practical-navmesh branches including `field-d-star-v0`.
