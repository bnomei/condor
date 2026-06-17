# Requirements — tra-star-v0

## Scope

This packet narrows the deferred pragmatic-navmesh family to one concrete preprocessing-aware descendant: static-navmesh, repeated-query `TRA*`, expressed as a prepared builder/artifact on top of `prepared-navmesh-foundation-v0`. It is intentionally narrower than the family lane: no rebundled `Channel Search` / `TA*` / `TRA*`, and no unrelated preprocessing-heavy policy choices beyond one bounded `TRA*` preparation strategy.

## Requirements

- R001: WHEN a caller wants repeated-query pragmatic-navmesh search on one validated static navmesh THE SYSTEM SHALL provide a bounded `TRA*` builder/prepared artifact that composes the landed prepared-navmesh substrate instead of redefining it.
- R002: WHEN the prepared `TRA*` artifact answers a query THE SYSTEM SHALL reuse the existing prepared-navmesh endpoint validation, connectivity or corridor materialization hooks, and funnel or string-pulling helpers instead of duplicating navmesh geometry logic.
- R003: WHEN `TRA*` returns a path THE SYSTEM SHALL emit a walkable polyline whose first and last vertices equal the query start and goal.
- R004: IF the start or goal cannot be located on the navmesh, or no corridor exists, THEN THE SYSTEM SHALL preserve the current deterministic invalid-start, invalid-goal, and no-path semantics already exposed by `Navmesh` and `PreparedNavmesh`.
- R005: WHEN deterministic benchmark or report capture is enabled THE SYSTEM SHALL support bounded `TRA*` preprocess and query coverage on the existing navmesh benchmark pack without widening the packet to a family-wide rollout.
- R006: WHEN implementing this packet THE SYSTEM SHALL stay above `prepared-navmesh-foundation-v0` and SHALL NOT reopen `Channel Search` or `TA*` behavior except where bounded reuse is required to seed or validate `TRA*`.
- R007: WHILE implementing this packet THE SYSTEM SHALL explicitly defer family rebundling and unrelated preprocessing-heavy policy choices, including alternative offline portal annotation schemes, broader multi-query cache families, new mesh-repartitioning substrates, and leaderboard expansion beyond this one descendant.
