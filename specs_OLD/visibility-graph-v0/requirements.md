# Requirements -- visibility-graph-v0

## Scope

Implement the first exact continuous comparator baseline for the polygon-scene
lane using visibility-graph shortest paths on the current raw polygon-scene
contract, without changing the existing grid pathfinding contract.

## Requirements

R001. WHEN the system exposes the first direct exact continuous comparator, THE
SYSTEM SHALL add a continuous search contract that is separate from the
current grid `Pathfinder` trait and grid `SearchResult` types.

R002. WHEN `VisibilityGraph` runs on a polygon scene, THE SYSTEM SHALL search
for an exact continuous piecewise-linear shortest path among disjoint simple
polygon obstacles for static point-agent scenes.

R003. WHEN `VisibilityGraph` solves the widened polygon scene pack, THE SYSTEM
SHALL return exact Euclidean path cost and a witness polyline whose endpoints
match the request and whose segments stay inside free space or valid boundary
contact.

R004. WHEN `VisibilityGraph` is given a blocked boundary-separator scene, THE
SYSTEM SHALL return explicit no-path instead of a bogus polyline.

R005. WHEN the first visibility-graph packet lands, THE SYSTEM SHALL validate
it against the repo-tracked polygon scene pack through deterministic
integration tests.

R006. THIS PACK SHALL not change the current grid manifests, weighted
manifests, or benchmark-report schema.

R007. THIS PACK SHALL not require triangulation, navmesh generation,
precomputed shortest-path maps, dynamic obstacle updates, or non-point-agent
inflation semantics in the first packet.
