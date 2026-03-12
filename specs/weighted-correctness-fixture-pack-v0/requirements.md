# Requirements -- weighted-correctness-fixture-pack-v0

## Scope

Strengthen the weighted correctness surface using the existing weighted public
contract without changing algorithm behavior, the weighted benchmark manifest,
or movement semantics.

## Requirements

R001. WHEN the system validates the current weighted toy fixtures, THE SYSTEM
SHALL preserve explicit exact-cost and no-path coverage for the cheaper-detour,
chokepoint, and unreachable weighted cases.

R002. WHEN the system validates manifest-backed weighted smoke fixtures, THE
SYSTEM SHALL assert path validity and exact optimal cost for both `AStar` and
`Dijkstra` on every scenario in the current frozen weighted benchmark pack.

R003. WHILE manifest-backed weighted smoke fixtures may admit multiple optimal
routes, THE SYSTEM SHALL not require one canonical path shape for those
weighted benchmark-scale fixtures.

R004. THE SYSTEM SHALL implement the weighted correctness pack using the
existing public API plus the existing test-local path-validation helpers.

R005. THIS PACK SHALL not modify the current weighted benchmark manifest,
weighted benchmark schema, or weighted algorithm implementations.
