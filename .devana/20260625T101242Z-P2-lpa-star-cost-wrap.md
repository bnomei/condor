DEVANA-FINDING: v1
Priority: P2 | Confidence: high | Security-sensitive: no | Status: fixed
Location: src/algorithms/lifelong_planning_astar.rs:170 | Slug: lpa-star-cost-wrap

# LPA* reported path cost wraps on large traversal costs

## Finding

`LifelongPlanningAStar::reconstruct_path` accumulates `total_cost` with unchecked `total_cost += step_cost as usize`. Internal search uses `f64` g-values correctly, but the exported `Path` cost and `SearchStats.path_cost` can wrap when per-cell traversal costs are large.

## Violated Invariant Or Contract

`docs/correctness-oracle-v0.md` judges weighted grids by cumulative traversal cost. `AStar` and `Dijkstra` use `checked_add` for path cost accumulation; LPA* (and D* Lite via shared pattern) should report the true sum.

## Oracle

Compare `result.stats.path_cost` to manual sum of `grid.traversal_cost` along reconstructed steps. `AStar` reference on same grid returns correct cost.

## Counterexample

1×3 open grid: cells (0,0) and (2,0) cost 1, middle cell (1,0) cost `usize::MAX`. Path (0,0)→(1,0)→(2,0). True cost is `1 + usize::MAX + 1`; wrapped `total_cost` is wrong.

## Why It Might Matter

Weighted replanning consumers using `stats.path_cost` for billing, comparison, or optimality checks get silently wrong values on high-cost terrains.

## Proof

**Counterexample value:** middle cell `traversal_cost = usize::MAX`.

**Control-flow trace:** `reconstruct_path` line 170: `total_cost += step_cost as usize` with no `checked_add` or saturation.

## Counterevidence Checked

`src/algorithms/astar.rs` and `src/algorithms/dijkstra.rs` use `checked_add`. LPA* tests use uniform cost-1 grids only. Internal `g_costs` remain correct in f64; only exported cost is wrong.

## Suggested Next Step

Use `checked_add` in `reconstruct_path` and return `None` or propagate overflow as failure. Mirror D* Lite if it shares the same reconstruction helper.

## Agent Handoff

After working this report, preserve the original finding body. Update line 2 `Status: ...` and the final `DEVANA-SUMMARY:` status. Use one of: `open`, `fixed`, `invalid`, `stale`, `duplicate`, `wontfix`. Add dated notes below with the evidence checked.

## Status Notes

- 2026-06-25: open by Devana. Initial report written from static source inspection.
- 2026-06-26: fixed. Confirmed `reconstruct_path` accumulated `total_cost += step_cost as usize` where `step_cost` was an f64 roundtrip of the traversal cost, wrapping on overflow. Now accumulate the exact `usize` traversal cost via `saturating_add`, matching the existing Dijkstra/AStar convention that treats `usize::MAX` as a representable maximum reported cost (Dijkstra's `supports_maximum_single_edge_cost` test). D* Lite is backed by `LifelongPlanningAStar` and shares this helper, so it is fixed transitively. Added regression test `reports_saturated_cost_on_large_traversal_cost` (passes).

DEVANA-KEY: src/algorithms/lifelong_planning_astar.rs:170 | P2 | lpa-star-cost-wrap
DEVANA-SUMMARY: Status=fixed | P2 high src/algorithms/lifelong_planning_astar.rs:170 - LPA* reconstruct_path uses unchecked usize addition for path cost, wrapping on large per-cell traversal costs.