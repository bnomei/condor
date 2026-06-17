# Requirements -- tra-star-waypoint-database-static-v0

## Scope

This packet narrows the remaining waypoint-database policy gap after
`tra-star-portal-transition-cache-v0` to one concrete reuse-first descendant:
a static waypoint database constructed at prepare-time from existing prepared
portal connectivity, with rebuild-only invalidation when the prepared navmesh
artifact is rebuilt.

## Requirements

- R001: WHEN a caller builds a repeated-query practical-navmesh artifact from a
  validated static navmesh THE SYSTEM SHALL provide one bounded prepared
  `TRA*` waypoint-database strategy that composes landed prepared substrate
  hooks.
- R002: WHEN the waypoint database is constructed THE SYSTEM SHALL derive
  waypoint entries from existing prepared portal and connectivity surfaces
  without redefining navmesh geometry or public contracts.
- R003: WHEN the descendant answers a query THE SYSTEM SHALL preserve existing
  deterministic invalid-start, invalid-goal, and no-path semantics already
  exposed by `Navmesh`, `PreparedNavmesh`, and `TRA*`.
- R004: WHEN the descendant returns a path THE SYSTEM SHALL emit a walkable
  polyline whose first and last vertices equal the query start and goal.
- R005: WHEN invalidation is required THE SYSTEM SHALL use rebuild-only
  invalidation tied to prepared-artifact rebuild for static navmesh scope and
  SHALL NOT introduce runtime mutation policies.
- R006: WHEN deterministic benchmark/report capture is enabled THE SYSTEM SHALL
  support bounded preprocess/query coverage for this descendant on the existing
  navmesh benchmark pack and report schema.
- R007: WHILE implementing this packet THE SYSTEM SHALL explicitly defer lazy
  insertion waypoint policies, adaptive eviction/multi-tier waypoint policies,
  broader cross-query cache-family bundles, mesh-repartitioning substrate work,
  dynamic-navmesh update handling, and rebundled practical-navmesh family
  rollout.
