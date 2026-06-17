# Requirements -- weighted-astar-v0

## Scope

Implement weighted A* for `condor` so the repo can compare a heuristic
weighted shortest-path algorithm against the canonical weighted `Dijkstra`
baseline on the frozen weighted benchmark pack.

## Requirements

R001. WHEN `AStar` searches a weighted 4-way grid, THE SYSTEM SHALL return an
optimal weighted shortest path or a correct no-path result under the existing
public `SearchResult` contract.

R002. WHEN weighted `AStar` prioritizes frontier nodes, THE SYSTEM SHALL use
an admissible heuristic aligned with the current 4-way movement model while
preserving current behavior on default-cost grids.

R003. WHEN `AStar` returns or inspects a weighted result, THE SYSTEM SHALL
report correct weighted `path_cost` and `visited_nodes` without assuming
unit-cost edges inside the weighted execution path.

R004. WHEN weighted correctness runs, THE SYSTEM SHALL verify `AStar` against
the current deterministic weighted toy fixtures without regressing the current
uniform correctness pack.

R005. WHEN the weighted benchmark lane executes, THE SYSTEM SHALL benchmark and
capture weighted `AStar` on the frozen weighted scenario pack alongside the
canonical `Dijkstra` baseline.

R006. WHEN `weighted-astar-v0` lands, THE SYSTEM SHALL preserve the current
uniform-pack benchmark ids and SHALL NOT modify the weighted benchmark
manifest contents in the same packet.
