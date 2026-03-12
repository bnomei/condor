# Requirements -- continuous-polygonal-foundation-v0

## Scope

Add the first continuous polygonal scene foundation to `condor` so later
continuous algorithms such as TFS can land behind a stable API, corpus, and
oracle boundary without changing the current grid contracts.

## Requirements

R001. WHEN the system models continuous polygonal scenes, THE SYSTEM SHALL
expose public scene primitives for bounded 2D Euclidean point-agent
pathfinding without changing the existing grid request/result contract.

R002. WHEN polygonal scenes are represented, THE SYSTEM SHALL model a bounded
walkable world boundary plus zero or more obstacle polygons so that reachable
and no-path continuous fixtures are both expressible.

R003A. WHEN polygonal obstacles are accepted by the foundation, THE SYSTEM
SHALL validate them as simple, pairwise-disjoint polygons inside the bounded
world so later continuous algorithms do not inherit malformed geometry.

R003. WHEN the system loads starter polygonal fixtures, THE SYSTEM SHALL
support a deterministic manifest-backed continuous scene pack with explicit
start, goal, world boundary, obstacle geometry, and oracle metadata.

R004. WHEN polygonal fixtures are used for correctness, THE SYSTEM SHALL
support exact Euclidean optimal-cost expectations for oracle-sized reachable
scenes and explicit no-path expectations for blocked scenes without
discretizing them into grids.

R005. WHEN the foundation lands, THE SYSTEM SHALL provide test-local validation
helpers for polygonal scene invariants, path validity, and oracle assertions
that later continuous algorithms can reuse.

R005A. WHEN exact polygonal oracle fixtures are loaded, THE SYSTEM SHALL treat
obstacle interiors as blocked while allowing witness paths to touch obstacle
edges and vertices as boundary contact.

R006. THIS PACK SHALL not implement TFS or any other continuous search
algorithm.

R007. THIS PACK SHALL not modify the current grid manifests, weighted
manifests, benchmark-report schema, or existing grid algorithm behavior.
