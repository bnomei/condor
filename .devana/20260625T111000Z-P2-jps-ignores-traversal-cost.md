DEVANA-FINDING: v1
Priority: P2 | Confidence: high | Security-sensitive: no | Status: fixed
Location: src/algorithms/jump_point_search.rs:181,289-295 | Slug: jps-ignores-traversal-cost

# Jump Point Search ignores per-cell traversal cost, returning wrong path_cost on weighted grids

## Finding

`JumpPointSearch` is a public `Pathfinder` implementation over `Grid`, the same trait and grid type used by `AStar` and `Dijkstra`. `Grid` exposes a public `set_traversal_cost` (src/grid/mod.rs:211) and a public `traversal_cost` accessor. A*/Dijkstra/Field-D*/HPA*/LPA* all charge `traversal_cost(neighbor)` per entered cell. JPS never reads `traversal_cost` at all: `jump_in_direction` increments `edge_cost += 1` per step (src/algorithms/jump_point_search.rs:295) and the relaxation does `next_cost = entry.cost_so_far + scan_stop.edge_cost` (line 181). The returned `SearchResult.path_cost` is therefore a raw step count, and the path JPS chooses minimizes step count rather than weighted cost.

## Violated Invariant Or Contract

For the same `Grid` and `SearchRequest`, two `Pathfinder` implementations should agree on `path_cost` and both should return a minimum-cost path. The cost model used by the majority of grid `Pathfinder`s in this crate (A*, Dijkstra, Field-D*, HPA*, LPA*) is "sum of `traversal_cost` of entered cells." JPS silently uses a different, incorrect model whenever any traversed cell has a non-unit cost.

## Oracle

Neighboring implementations: `src/algorithms/astar.rs:285` (`.traversal_cost(neighbor)` as edge cost) and `Dijkstra` agree with each other and with the true weighted cost. `rg traversal_cost src/algorithms/` shows astar, dijkstra, field_d_star, hpastar, lifelong_planning_astar all consume it; only jump_point_search and rectangular_symmetry_reduction never do. The crate already has weighted-correctness tests (`tests/weighted_correctness_fixture_pack_v0.rs`) establishing weighted grids as in-contract for grid solvers.

## Counterexample

`Grid::new(8, 1)`, `grid.set_traversal_cost(Point::new(4, 0), 5)`, request `(0,0) -> (7,0)`. A*/Dijkstra report `path_cost = 11` (cells 1,2,3 at cost 1; cell 4 at cost 5; cells 5,6,7 at cost 1). `JumpPointSearch` jumps straight through the corridor and returns `path_cost = Some(7)`. On a grid where a cheaper detour exists around a costly cell, JPS additionally returns a non-optimal route.

## Why It Might Matter

This is a benchmarking/comparison library: a consumer comparing solver outputs on a weighted grid, or anyone calling the publicly exported `JumpPointSearch` (src/lib.rs:83) on a grid that has had `set_traversal_cost` applied, silently gets an authoritative-looking but wrong `path_cost` and a possibly suboptimal path. No error or panic signals the discrepancy.

## Proof

- Contract mismatch / cross-entry mismatch: same `Pathfinder` trait, same `Grid`, divergent cost model versus `AStar`/`Dijkstra`.
- Control-flow trace: `jump_in_direction` (`edge_cost += 1`, line 295) -> relaxation `next_cost = cost_so_far + edge_cost` (line 181) -> `SearchResult::found` path cost is step count. `traversal_cost` is never called in the file (`rg` confirms none).

## Counterevidence Checked

- The `Pathfinder` trait (src/search.rs:58) has no doc guaranteeing optimality, and JPS is canonically a uniform-cost algorithm; but nothing in code/docs restricts the grid passed to JPS to unit cost, and JPS shares the weight-bearing `Grid` API. The solver portfolio steers weighted grids to Dijkstra, so the library's own pipelines do not trip this — reachability is via direct use of the public `JumpPointSearch` type, hence P2 (concrete proof, bounded/uncertain impact) rather than P1.
- JPS/RSR step costs cannot overflow (bounded by path length), so the unchecked `+` is safe; the defect is the wrong cost model, not overflow.

## Suggested Next Step

Decide the intended contract: either document `JumpPointSearch` as unit-cost-only and reject (or assert against) grids carrying non-unit `traversal_cost`, or have the jump scan accumulate `traversal_cost` of each stepped-over cell so `path_cost` matches A*/Dijkstra.

## Agent Handoff

After working this report, preserve the original finding body. Update line 2 `Status: ...` and the final `DEVANA-SUMMARY:` status. Use one of: `open`, `fixed`, `invalid`, `stale`, `duplicate`, `wontfix`. Add dated notes below with the evidence checked.

## Status Notes

- 2026-06-25: open by Devana. Confirmed JPS never reads `traversal_cost` (rg), both JPS and RSR publicly re-exported, A*/Dijkstra honor weights; counterexample traced statically.
- 2026-06-27: fixed via the report's option 2 (accumulate traversal cost) plus a documented contract. The `Pathfinder::search` trait returns `SearchResult` with no error channel, so option 1's "reject" could only panic or fake no-path; option 2 aligns JPS with every other grid `Pathfinder`. Changes: `jump_in_direction` now tracks a separate `edge_weight` (sum of `Grid::traversal_cost` of entered cells) alongside the step-count `edge_cost` (kept for jump-length diagnostics); relaxation uses `edge_weight`; `reconstruct_path` builds the path with `from_steps_with_cost(steps, best_costs[goal])` instead of `from_steps` (which had hard-coded step count). On uniform grids weighted cost == step count, so all existing JPS/correctness fixtures are unchanged. Because JPS pruning still assumes uniform cost, the public type now documents that on weighted grids the path may be cost-suboptimal even though `path_cost` is accurate, steering callers to Dijkstra/AStar for guaranteed weighted optimality. Added regression test `charges_per_cell_traversal_cost_matching_dijkstra` (path_cost 11, agrees with Dijkstra). Note: RSR has the same defect — tracked separately as rsr-ignores-traversal-cost.

DEVANA-KEY: src/algorithms/jump_point_search.rs:181,289-295 | P2 | jps-ignores-traversal-cost
DEVANA-SUMMARY: Status=fixed | P2 high src/algorithms/jump_point_search.rs:181 - JumpPointSearch counts steps and never reads Grid::traversal_cost, so path_cost and path optimality are wrong on weighted grids while sibling A*/Dijkstra are correct.
