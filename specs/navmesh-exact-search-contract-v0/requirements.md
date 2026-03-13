# Requirements -- navmesh-exact-search-contract-v0

## Scope

Implement the first exact-search contract and oracle packet for the deterministic
navmesh lane by adding a stable navmesh algorithm-facing entrypoint plus exact
starter navmesh oracles, without yet implementing `polyanya-v0`,
channel-search families, automatic triangulation from raw polygon scenes, or
new benchmark/report work.

## Requirements

R001. WHEN the first exact navmesh packet lands after
`navmesh-foundation-v0`, THE SYSTEM SHALL expose a dedicated navmesh search
contract that stays separate from the grid `Pathfinder` trait and the raw
polygon-scene `PolygonPathfinder` contract.

R002. WHEN future navmesh algorithms return a result, THE SYSTEM SHALL preserve
continuous polyline semantics with exact `f64` path cost and explicit no-path
outcomes on the navmesh substrate.

R003. WHEN the system loads starter navmesh fixtures for exact-search work,
THE SYSTEM SHALL support deterministic exact-path-cost or no-path oracles
instead of reachability-only expectations.

R004. WHEN starter navmesh fixtures are validated, THE SYSTEM SHALL reject
inconsistent exact-oracle metadata, invalid witness paths, and query endpoints
outside navmesh coverage.

R005. WHEN `navmesh-exact-search-contract-v0` validates, THE SYSTEM SHALL
provide deterministic integration coverage that proves exact reachable-oracle
loading, no-path loading, and reusable navmesh path-validity assertions for
future exact navmesh algorithms.

R006. THIS PACK SHALL not implement `polyanya-v0`, channel-search families,
automatic triangulation from raw polygon scenes, or new benchmark/report
packets.
