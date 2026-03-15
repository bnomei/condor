# Requirements — prepared-navmesh-foundation-v0

## Scope

This packet introduces the reusable builder/prepared control surface required
for preprocessing-aware pragmatic navmesh descendants on the current static
navmesh substrate. It is intentionally a substrate packet, not a direct
`TRA*` descendant.

## Requirements

- R001: WHEN a caller wants reusable repeated-query navmesh support THE SYSTEM SHALL provide a dedicated builder/prepared control surface that constructs a prepared artifact from one validated static `Navmesh`.
- R002: WHEN the prepared artifact is built THE SYSTEM SHALL preserve the existing navmesh query contract and expose reusable query-local substrate helpers needed by later descendants, including endpoint validation, connectivity or corridor seeding access, and portal or neighbor lookup, without embedding descendant-specific search policy.
- R003: WHEN preparation fails because the source navmesh is invalid or cannot support the prepared control surface THE SYSTEM SHALL return an explicit build error instead of falling through to descendant-specific behavior.
- R004: WHEN a caller uses the prepared artifact for endpoint resolution or connectivity checks THE SYSTEM SHALL preserve the current deterministic invalid-start, invalid-goal, and no-path semantics already exposed by the one-shot navmesh substrate.
- R005: WHEN implementing this packet THE SYSTEM SHALL reuse the existing navmesh validation, query semantics, corridor materialization, and fixed benchmark-fixture substrate instead of redefining the navmesh contract or duplicating geometry logic.
- R006: WHEN deterministic coverage is added THE SYSTEM SHALL prove that the prepared control surface reproduces the current starter-navmesh locator, connectivity, and corridor substrate behavior on bounded fixtures without adding a direct `Channel Search`, `TA*`, or `TRA*` descendant.
- R007: WHILE implementing this packet THE SYSTEM SHALL explicitly defer direct `TRA*`, preprocessing-heavy descendant algorithm policy, cross-query refinement or cache semantics beyond the generic prepared substrate, and any rebundled `Channel Search` / `TA*` / `TRA*` family rollout.
