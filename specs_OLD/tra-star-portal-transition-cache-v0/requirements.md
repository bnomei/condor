# Requirements -- tra-star-portal-transition-cache-v0

## Scope

This packet narrows post-`tra-star-v0` practical-navmesh follow-on work to one
concrete descendant: a prepared `TRA*` portal-transition cache strategy for
static navmesh repeated queries. The packet must reuse the landed
`PreparedNavmesh` substrate and the current navmesh benchmark/report surfaces.
It must not rebundle the broader family.

## Requirements

- R001: WHEN a caller builds a repeated-query practical-navmesh artifact from a validated static navmesh THE SYSTEM SHALL provide one bounded prepared `TRA*` portal-transition cache strategy that composes the landed prepared substrate.
- R002: WHEN the cached descendant answers a query THE SYSTEM SHALL reuse existing prepared endpoint validation, connectivity or corridor materialization hooks, and funnel or string-pulling helpers instead of duplicating navmesh geometry logic.
- R003: WHEN the cached descendant returns a path THE SYSTEM SHALL emit a walkable polyline whose first and last vertices equal the query start and goal.
- R004: IF the start or goal cannot be located on the navmesh, or no corridor exists, THEN THE SYSTEM SHALL preserve the deterministic invalid-start, invalid-goal, and no-path semantics already exposed by `Navmesh`, `PreparedNavmesh`, and `TRA*`.
- R005: WHEN deterministic benchmark or report capture is enabled THE SYSTEM SHALL support bounded preprocess/query coverage for this cached descendant on the existing navmesh benchmark pack and report schema.
- R006: WHEN both baseline `TRA*` and the cached descendant solve the same deterministic navmesh scenario THE SYSTEM SHALL preserve path-cost parity (cached path cost less than or equal to baseline `TRA*` path cost).
- R007: WHILE implementing this packet THE SYSTEM SHALL explicitly defer waypoint-database descendants, broader cross-query cache-family bundles beyond one portal-transition strategy, mesh-repartitioning substrate work, dynamic-navmesh update handling, and rebundled `Channel Search` / `TA*` / `TRA*` rollout.
