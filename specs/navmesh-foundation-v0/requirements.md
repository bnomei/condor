# Requirements -- navmesh-foundation-v0

## Scope

Implement the first deterministic navmesh substrate packet for continuous
pathfinding by defining a convex navmesh contract, starter fixtures, and
point-location/connectivity validation, without introducing `polyanya-v0`,
channel-search families, automatic triangulation from arbitrary polygon scenes,
or new benchmark-wave work.

## Requirements

R001. WHEN `navmesh-foundation-v0` lands after the raw polygon continuous lane
already supports one-shot exact, benchmark, and repeated-query exact work, THE
SYSTEM SHALL add a dedicated navmesh contract that remains separate from the
grid API and the raw polygon one-shot `PolygonPathfinder` contract.

R002. WHEN the system loads a starter navmesh fixture, THE SYSTEM SHALL expose
convex cells, adjacency, and portal geometry that future exact navmesh
algorithms can consume without inferring topology from raw polygons at query
time.

R003. WHEN the system validates a navmesh fixture, THE SYSTEM SHALL reject
non-convex cells, broken adjacency, invalid portals, and inconsistent
connectivity metadata.

R004. WHEN the system receives a start/goal query on the navmesh substrate,
THE SYSTEM SHALL support deterministic point-location semantics and explicit
invalid-query or no-path outcomes for points outside walkable navmesh coverage
or disconnected regions.

R005. WHEN `navmesh-foundation-v0` validates, THE SYSTEM SHALL provide
deterministic starter navmesh fixtures plus integration coverage that proves
point placement, adjacency traversal, and no-path semantics on the new
substrate.

R006. THIS PACK SHALL not implement `polyanya-v0`, channel-search families,
automatic triangulation from arbitrary polygon scenes, or new benchmark/report
packets in the first foundation wave.
