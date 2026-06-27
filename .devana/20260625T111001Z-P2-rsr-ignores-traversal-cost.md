DEVANA-FINDING: v1
Priority: P2 | Confidence: high | Security-sensitive: no | Status: fixed
Location: src/algorithms/rectangular_symmetry_reduction.rs:119,662-683 | Slug: rsr-ignores-traversal-cost

# Rectangular Symmetry Reduction ignores per-cell traversal cost, returning wrong path_cost on weighted grids

## Finding

`RectangularSymmetryReduction` is a public `Pathfinder` implementation (src/lib.rs:86) over the same weight-bearing `Grid` as `AStar`/`Dijkstra`. Its cardinal successor emitter charges a fixed `f(target_index, 1)` (src/algorithms/rectangular_symmetry_reduction.rs:662, 669, 676, 683) and its macro-edges use distance-based costs; the search accumulates `next_cost = entry.cost_so_far + edge_cost` (line 119). RSR never calls `traversal_cost` (confirmed by `rg`). On a grid carrying non-unit per-cell costs, the returned `SearchResult.path_cost` is a step/distance count rather than the weighted cost, and the chosen route minimizes the wrong quantity.

## Violated Invariant Or Contract

Two `Pathfinder` implementations over the same `Grid` and `SearchRequest` should agree on `path_cost` and both return a minimum-cost path. The cost model honored by A*, Dijkstra, Field-D*, HPA*, and LPA* is "sum of `traversal_cost` of entered cells." RSR silently uses unit/Manhattan costs.

## Oracle

Neighboring implementations: `src/algorithms/astar.rs:285` and `Dijkstra` charge `traversal_cost(neighbor)`. `rg traversal_cost src/algorithms/` confirms RSR (and JPS) are the only grid solvers that never read it. Weighted-correctness tests (`tests/weighted_correctness_fixture_pack_v0.rs`, `tests/weighted_cost_fixture_pack_v0.rs`) establish weighted grids as in-contract.

## Counterexample

Build the existing test scene `Grid::new(8, 5)` with a room/doorway (cf. `connects_inserted_room_endpoints_through_a_doorway`), then `grid.set_traversal_cost` to 5 on one cell on RSR's chosen route. A*/Dijkstra report the higher weighted cost and may route around the costly cell; RSR keeps unit/Manhattan costs and reports the lower (wrong) `path_cost`, returning a route that needlessly crosses the expensive cell.

## Why It Might Matter

A consumer calling the publicly exported `RectangularSymmetryReduction` on a weighted grid, or comparing solver outputs in this benchmarking library, silently gets a wrong `path_cost` and a possibly suboptimal path with no error signal.

## Proof

- Contract mismatch / cross-entry mismatch: same `Pathfinder` trait and `Grid`, divergent cost model versus `AStar`/`Dijkstra`.
- Control-flow trace: `for_each_cardinal_successor` emits cost `1` (lines 662-683); macro-edge emission uses Manhattan distance; `search` accumulates at line 119; reconstruction reports step/distance cost. `traversal_cost` is never read.

## Counterevidence Checked

- `Pathfinder` (src/search.rs:58) documents no optimality guarantee, but nothing restricts RSR's grid to unit cost, and RSR shares the weight-bearing `Grid` API. The solver portfolio routes weighted grids to Dijkstra, so library pipelines do not trip this; reachability is via direct use of the public `RectangularSymmetryReduction` type — hence P2, same class as the JPS finding [[jps-ignores-traversal-cost]].
- Unit/Manhattan costs cannot overflow (bounded by grid size), so the unchecked `+` at line 119 is safe; the defect is the wrong cost model.

## Suggested Next Step

Either document/enforce RSR as unit-cost-only (reject grids with non-unit `traversal_cost`), or fold `traversal_cost` of entered cells into both the cardinal successor costs and the materialized macro-edge weights so RSR agrees with A*/Dijkstra.

## Agent Handoff

After working this report, preserve the original finding body. Update line 2 `Status: ...` and the final `DEVANA-SUMMARY:` status. Use one of: `open`, `fixed`, `invalid`, `stale`, `duplicate`, `wontfix`. Add dated notes below with the evidence checked.

## Status Notes

- 2026-06-25: open by Devana. Confirmed RSR never reads `traversal_cost` (rg), public re-export verified, cost sites traced statically. Same mechanism as the JPS finding in a distinct file.
- 2026-06-27: fixed. Confirmed RSR's cardinal successors charge `1` and macro/adapter edges use distance, so `path_cost` was a step/distance count. Unlike JPS, RSR's macro-edge symmetry abstraction (collapsing empty rectangles) is only valid under uniform cost — folding weights into the internal macro-edge precompute would be a large, unsound rework (interior cells are not interchangeable when weighted). Instead, recompute the reported `path_cost` from the materialized path: added `weighted_path_cost(grid, &steps)` summing `traversal_cost` of entered cells (saturating), and switched both path-building sites (`reconstruct_path` and the same-room `direct_room_path` case) from `Path::from_steps` to `from_steps_with_cost`. The internal uniform-cost search is unchanged, so on uniform grids cost == step count and all existing fixtures pass; on weighted grids `path_cost` is now accurate for the returned path. Documented on the public type that the route may be cost-suboptimal on weighted grids (steer to Dijkstra/AStar). Added regression test `charges_per_cell_traversal_cost_matching_dijkstra` (cost 11, equals manual sum and Dijkstra). Mirrors [[jps-ignores-traversal-cost]].

DEVANA-KEY: src/algorithms/rectangular_symmetry_reduction.rs:119,662-683 | P2 | rsr-ignores-traversal-cost
DEVANA-SUMMARY: Status=fixed | P2 high src/algorithms/rectangular_symmetry_reduction.rs:119 - RectangularSymmetryReduction uses fixed unit/Manhattan edge costs and never reads Grid::traversal_cost, so path_cost and optimality are wrong on weighted grids while sibling A*/Dijkstra are correct.
