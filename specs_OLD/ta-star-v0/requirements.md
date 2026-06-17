# Requirements — ta-star-v0

## Scope

This packet narrows the deferred pragmatic-navmesh family to one concrete
descendant: static-navmesh, query-local `TA*`, expressed as bounded repeated
refinement over one current-query corridor with no `TRA*`, no preprocessing-
heavy acceleration, and no family rebundling.

## Requirements

- R001: WHEN a caller requests a path between two points on the same reachable static navmesh THE SYSTEM SHALL compute a `TA*` path by starting from one deterministic current-query corridor and applying bounded repeated refinement for that same query only.
- R002: WHEN the planner materializes a route THE SYSTEM SHALL reuse the existing navmesh query validation, cell-corridor construction, and funnel or string-pulling helpers instead of duplicating geometry logic.
- R003: WHEN `TA*` returns a path THE SYSTEM SHALL emit a walkable polyline whose first and last vertices equal the query start and goal.
- R004: IF the start or goal cannot be located on the navmesh, or no corridor exists, THEN THE SYSTEM SHALL report that no path is available.
- R005: WHEN both `ChannelSearch` and `TA*` solve the same deterministic navmesh benchmark scenario THE SYSTEM SHALL ensure the reported `TA*` path cost is less than or equal to the `ChannelSearch` path cost for that scenario.
- R006: WHERE practical-navmesh benchmark or report capture is enabled, THE SYSTEM SHALL support deterministic `ta-star` coverage on the existing navmesh benchmark pack without requiring a new family packet.
- R007: WHILE implementing this packet THE SYSTEM SHALL avoid `TRA*`, persistent or offline preprocessing caches, cross-query refinement reuse, and family-wide rollout work that would widen the packet beyond one repeated-refinement `TA*` policy.
