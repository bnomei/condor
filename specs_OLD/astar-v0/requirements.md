# Requirements -- astar-v0

## Scope

Implement the first alternate pathfinding algorithm for the current `condor`
baseline: A* on the unweighted 4-way grid model already exercised by BFS.

## Requirements

R001. WHEN `AStar` searches the current uniform-cost 4-way grid model, THE
SYSTEM SHALL return a correct shortest path or a correct no-path result under
the same public `SearchResult` contract used by `Bfs`.

R002. WHEN `AStar` explores the current baseline grid model, THE SYSTEM SHALL
use a Manhattan-distance heuristic so the algorithm remains aligned with the
current 4-way movement semantics.

R003. WHEN `AStar` returns a result, THE SYSTEM SHALL report `visited_nodes`
and `path_cost` through the existing `SearchStats` fields.

R004. WHEN the crate exposes baseline algorithms, THE SYSTEM SHALL export
`AStar` through the public library surface alongside `Bfs`.

R005. WHEN `astar-v0` lands, THE SYSTEM SHALL validate `AStar` against the
current correctness fixture pack so the first alternate algorithm is proven
against the same starter cases as BFS.
