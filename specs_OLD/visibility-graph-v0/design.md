# Design -- visibility-graph-v0

## Summary

The repo now has a validated polygon-scene substrate, a widened six-scene
continuous evaluator, and a Tavily-backed competitor slate. The next bounded
step is to land a canonical exact baseline on the current polygon-scene
contract before broadening direct TFS work.

This packet adds a first exact `VisibilityGraph` descendant:

- static point-agent polygon scenes only
- exact mode only
- deterministic integration coverage against the current polygon scene pack
- no benchmark/report widening yet

## Proposed shape

- Add a separate continuous search surface, likely in a new `src/continuous.rs`
  module, such as:
  - `PolygonPath`
  - `PolygonSearchStats`
  - `PolygonSearchResult`
  - `PolygonPathfinder`
- Add `VisibilityGraph` as the first concrete continuous algorithm in
  `src/visibility_graph.rs`.
- Reuse the existing polygon-scene substrate and oracle/test helper surface.

## Algorithm boundary

The first packet should implement a bounded exact visibility-graph search:

- build a node set from `start`, `goal`, and all obstacle vertices
- connect mutually visible node pairs with Euclidean edge weights
- run Dijkstra over that graph
- reconstruct the optimal polyline if one exists
- return explicit no-path when the graph has no `start -> goal` route

This packet does not need later continuous families:

- no TFS branch-and-fracture search
- no shortest-path-map preprocessing
- no navmesh conversion
- no Polyanya or TA* / TRA* work

## Key design choices

Keep the continuous contract separate from the grid contract.

Why:

- continuous paths are polylines over `Point2`, not grid `Path`
- continuous cost is `f64`, not integer cell cost
- the current grid `SearchStats` surface is not the right semantic contract for
  polygonal pathfinding

Preserve current polygon fixture semantics.

Why:

- the widened pack already encodes exact/no-path oracles
- boundary contact with obstacle edges and vertices is allowed
- the first exact comparator should fit the existing continuous evaluator
  without rewriting fixture semantics

## Verification

- `cargo test`
- `cargo fmt --all`
- `cargo clippy --all-targets --all-features -- -D warnings`
