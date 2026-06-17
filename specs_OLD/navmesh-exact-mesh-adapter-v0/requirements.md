# Requirements -- navmesh-exact-mesh-adapter-v0

## Scope

Add the missing exact adapter layer between the current deterministic
`Navmesh` substrate and future exact navmesh algorithms, so portal subsegments
on longer cell boundaries preserve the correct turn semantics before
`polyanya-v0` lands. This packet must stay bounded to the current starter
navmesh pack and must not introduce a concrete navmesh algorithm, new
benchmark/report work, automatic triangulation from raw polygon scenes, or
pragmatic channel-search families.

## Requirements

R001. WHEN `navmesh-exact-mesh-adapter-v0` lands after
`navmesh-exact-search-contract-v0`, THE SYSTEM SHALL add a reusable
algorithm-facing exact adapter surface for the current deterministic `Navmesh`
contract without modifying the grid `Pathfinder` trait or the raw polygon-scene
`PolygonPathfinder` contract.

R002. WHEN a navmesh portal is only a subsegment of a longer cell boundary, THE
SYSTEM SHALL preserve the exact turn/block semantics at the portal endpoints so
that non-portal boundary continuations stay blocked while legal portal-endpoint
turns remain available.

R003. WHEN the adapter is exercised on the starter navmesh fixture pack, THE
SYSTEM SHALL support the exact reachable oracles and explicit no-path oracle
already frozen by `navmesh-exact-search-contract-v0`.

R004. WHEN this packet lands, THE SYSTEM SHALL provide deterministic validation
coverage for the adapter semantics so later exact navmesh algorithm packets can
reuse the same proof surface instead of rebuilding it ad hoc.

R005. THIS PACK SHALL not implement `Polyanya`, channel search / TA* / TRA*,
automatic triangulation from raw polygon scenes, dynamic obstacle handling,
agent-radius inflation, or benchmark/report widening.
