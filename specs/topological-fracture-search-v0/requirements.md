# Requirements -- topological-fracture-search-v0

## Scope

Implement the first bounded `TopologicalFractureSearch` pathfinder for the
repo’s continuous polygon-scene lane using the current public polygon-scene
API and widened starter pack, without changing the existing grid pathfinding
contract.

## Requirements

R001. WHEN `TopologicalFractureSearch` lands after `visibility-graph-v0`, THE
SYSTEM SHALL reuse the existing continuous search contract instead of
modifying the current grid `Pathfinder` trait or grid `SearchResult` types.

R002. WHEN `TopologicalFractureSearch` runs on a polygon scene, THE SYSTEM
SHALL search for an exact continuous piecewise-linear path for static
point-agent scenes with disjoint simple polygon obstacles.

R003. WHEN `TopologicalFractureSearch` solves the widened polygon scene pack,
THE SYSTEM SHALL return exact Euclidean path cost and a witness polyline whose
endpoints match the request and whose segments stay inside free space or valid
boundary contact.

R004. WHEN `TopologicalFractureSearch` is given a blocked boundary-separator
scene, THE SYSTEM SHALL return explicit no-path instead of a bogus polyline.

R005. WHEN the first TFS packet lands, THE SYSTEM SHALL validate it against the
repo-tracked polygon scene pack through deterministic integration tests.

R006. THIS PACK SHALL not change the current grid manifests, weighted manifests,
or benchmark-report schema.

R007. THIS PACK SHALL not implement anytime search, dynamic obstacle updates,
or non-point-agent inflation semantics in the first packet.
