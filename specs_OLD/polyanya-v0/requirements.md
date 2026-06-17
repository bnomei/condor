# Requirements -- polyanya-v0

## Scope

Implement the first exact online navmesh pathfinder for the deterministic
convex-navmesh lane using the reusable exact navmesh search contract and exact
starter navmesh oracles, without introducing channel-search families,
automatic triangulation from raw polygon scenes, dynamic obstacle updates,
agent-radius inflation, or new benchmark/report work.

## Requirements

R001. WHEN `polyanya-v0` lands after `navmesh-exact-search-contract-v0`, THE
SYSTEM SHALL reuse the existing navmesh exact-search contract instead of
modifying the current grid `Pathfinder` trait or the raw polygon-scene
`PolygonPathfinder` contract.

R002. WHEN `Polyanya` runs on the deterministic convex-navmesh substrate, THE
SYSTEM SHALL search for an exact continuous piecewise-linear shortest path on
static point-agent navigation meshes.

R003. WHEN `Polyanya` solves the starter navmesh fixture pack, THE SYSTEM
SHALL return exact `f64` path cost and a witness polyline whose endpoints
match the query and whose segments stay inside navmesh coverage.

R004. WHEN `Polyanya` is given a disconnected navmesh query, THE SYSTEM SHALL
return explicit no-path instead of a bogus polyline.

R005. WHEN the first `Polyanya` packet lands, THE SYSTEM SHALL validate it
against the repo-tracked starter navmesh pack through deterministic
integration tests.

R006. THIS PACK SHALL not implement channel search, TA*, TRA*, automatic
triangulation from raw polygon scenes, dynamic obstacle updates, agent-radius
inflation, or benchmark/report widening in the first packet.
