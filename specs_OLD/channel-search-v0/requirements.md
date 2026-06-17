# Requirements — channel-search-v0

## Scope

This packet narrows the deferred `channel-search-family-v0` branch to one concrete descendant: static-navmesh, single-shot `Channel Search`, with no `TA*`, no `TRA*`, and no preprocessing-heavy acceleration.

## Requirements

- R001: WHEN a caller requests a path between two points on the same reachable static navmesh THE SYSTEM SHALL compute a channel-search corridor for that single query.
- R002: WHEN the planner materializes a route THE SYSTEM SHALL reuse the existing navmesh locator or adapter, corridor construction, and funnel or string-pulling helpers instead of duplicating geometry logic.
- R003: WHEN a corridor is found THE SYSTEM SHALL return a walkable polyline whose first and last vertices equal the query start and goal.
- R004: IF the start or goal cannot be located on the navmesh, or no corridor exists, THEN THE SYSTEM SHALL report that no path is available.
- R005: WHERE practical navmesh benchmark or report capture is enabled, THE SYSTEM SHALL support deterministic channel-search coverage for this bounded descendant without widening the packet to `TA*` or `TRA*`.
- R006: WHILE implementing this packet THE SYSTEM SHALL avoid preprocessing-heavy caches or repeated-refinement state that would make the result a `TA*` or `TRA*` descendant instead of `Channel Search`.
