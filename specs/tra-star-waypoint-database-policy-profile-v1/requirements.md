# Requirements -- tra-star-waypoint-database-policy-profile-v1

## Scope

This packet defines one bounded post-demotion practical-navmesh consolidation:
a stable waypoint-cache policy surface for prepared `TRA*` with one explicit
`V1` preset that reuses the landed fixed admission threshold, fixed promotion
rule, fixed demotion rule, segmented cost-aware cache shape, and current
navmesh preprocess/query benchmark-report surfaces without widening search
semantics.

## Requirements

- R001: WHEN a caller selects the stable prepared `TRA*` waypoint-cache policy
  surface THE SYSTEM SHALL expose one explicit `V1` preset that consolidates
  the landed fixed admission threshold, fixed promotion rule, and fixed
  demotion rule into one cohesive user-facing capability.
- R002: WHEN the `V1` preset is built THE SYSTEM SHALL derive candidates from
  the existing prepared portal/connectivity surfaces and SHALL NOT redefine
  navmesh geometry, query semantics, or unrelated algorithm contracts.
- R003: WHEN the `V1` preset handles queries THE SYSTEM SHALL preserve the
  existing deterministic invalid-start, invalid-goal, and no-path semantics
  exposed by `Navmesh`, `PreparedNavmesh`, and current `TRA*` descendants.
- R004: WHEN a path is returned through the stable policy surface THE SYSTEM
  SHALL emit a walkable polyline whose first and last vertices equal query
  start and goal.
- R005: WHEN the `V1` preset manages waypoint retention THE SYSTEM SHALL keep
  the landed fixed admission threshold of `2.5`, SHALL keep the landed fixed
  two-hit promotion rule, SHALL keep the landed direct protected demotion rule,
  and SHALL NOT introduce alternate profile tuning, adaptive controls, or
  broader retention-family rebundling.
- R006: WHEN benchmark/report capture is enabled THE SYSTEM SHALL support one
  canonical `tra-star-waypoint-database-policy-profile-v1` naming surface on
  the existing navmesh benchmark pack and report schema.
- R007: WHILE implementing this packet THE SYSTEM SHALL explicitly defer
  alternate profile presets, alternate admission/promotion/demotion families,
  alternate scored/cost-aware formulas, broader multi-tier waypoint-policy
  families, hybrid waypoint-plus-bundle packets, mesh-repartitioning substrate
  work, cross-family rebundling, and non-practical-navmesh branches.
