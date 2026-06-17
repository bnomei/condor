# Requirements -- tra-star-waypoint-database-lazy-query-v0

## Scope

This packet defines one bounded post-waypoint practical-navmesh descendant:
query-local lazy waypoint insertion for prepared `TRA*` on top of landed
prepared substrate and existing navmesh preprocess/query benchmark-report
surfaces.

## Requirements

- R001: WHEN a caller issues a query on prepared static navmesh THE SYSTEM
  SHALL support one bounded query-local lazy waypoint insertion policy for
  prepared `TRA*`.
- R002: WHEN lazy waypoint insertion occurs THE SYSTEM SHALL derive inserted
  waypoint candidates from existing prepared portal/connectivity surfaces and
  SHALL NOT redefine navmesh geometry or public contracts.
- R003: WHEN a query is processed THE SYSTEM SHALL preserve deterministic
  invalid-start, invalid-goal, and no-path semantics already exposed by
  `Navmesh`, `PreparedNavmesh`, and current `TRA*` descendants.
- R004: WHEN a path is returned THE SYSTEM SHALL emit a walkable polyline whose
  first and last vertices equal the query start and goal.
- R005: WHEN waypoint insertion state is managed THE SYSTEM SHALL keep it
  query-local for this packet and SHALL NOT introduce adaptive eviction,
  multi-tier cache policy, or broader cross-query waypoint policy families.
- R006: WHEN benchmark/report capture is enabled THE SYSTEM SHALL support
  bounded preprocess/query evidence capture for this descendant on the existing
  navmesh benchmark pack and report schema.
- R007: WHILE implementing this packet THE SYSTEM SHALL explicitly defer
  adaptive or multi-tier waypoint policy families, hybrid waypoint-plus-bundle
  packets, mesh-repartitioning substrate work, cross-family practical-navmesh
  rebundling, and non-practical-navmesh branches including `field-d-star-v0`.
