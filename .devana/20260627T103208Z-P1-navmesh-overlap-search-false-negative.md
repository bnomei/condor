DEVANA-FINDING: v1
DEVANA-STATE: fixed | P1 | high | security=no
DEVANA-KEY: src/navmesh/mod.rs:234-238 | navmesh-overlap-search-false-negative

# Navmesh query reports Connected but corridor pathfinders return not_found on overlapping cells

## Finding

After the prior overlap fix, `Navmesh::query` correctly uses multi-source BFS and returns `Connected` when any overlapping containing cell reaches the goal. However, the returned `start_cell` and `goal_cell` remain `locate_cells(..).first()`, and all corridor-based pathfinders (`ChannelSearch`, `TAStar`, `PreparedTRAStar`) seed BFS from that single `start_cell` only. When the lowest-index overlapping cell has no portal path to the goal but a higher-index overlapping cell does, `query` says connected while search returns `not_found`.

## Violated Invariant Or Contract

When `Navmesh::query` returns `NavmeshQueryResult::Connected { start_cell, goal_cell }`, endorsed navmesh pathfinders (`SolverPortfolio` recommends `TRAStarBuilder` for exact navmesh routing) must find a path for the same query. The module comment at `cells_connected` states that the first-cell choice must not gate connectivity, but corridor search still gates routing on the first cell IDs returned from `query`.

## Oracle

Regression test `query_routes_through_overlapping_cell_that_connects_to_goal` in `tests/navmesh_foundation_v0.rs` asserts only `Connected` on the overlap fixture; it does not assert that `ChannelSearch` or `TRAStar` succeed. `Navmesh::validate()` permits overlapping cells.

## Counterexample

Navmesh with cells `overlap-a` (index 0) and `overlap-b` (index 1) sharing `[0,2]×[0,2]`, plus `goal-c` (index 2) at `[2,4]×[0,2]`, with the only portal connecting cell 1 to cell 2. Query `start=(1.0, 1.0)`, `goal=(3.0, 1.0)`:

1. `navmesh.query` → `Connected { start_cell: 0, goal_cell: 2 }` (routing valid via cell 1).
2. `ChannelSearch.search` calls `search_cell_corridor(navmesh, 0, 2)`.
3. Cell 0 has no portal neighbors → BFS never reaches cell 2 → `not_found`.

## Why It Might Matter

Integrations that trust `query().is_connected()` before calling `TRAStarBuilder` or `ChannelSearch` get false negatives on overlapping navmesh definitions. This is distinct from the prior `navmesh-overlap-false-nopath` fix, which corrected `query` itself; corridor consumers were not updated to search from the correct containing cell.

## Proof

**Cross-entry mismatch:** `query` uses multi-source connectivity but returns first-only cell IDs; `search_cell_corridor` seeds from a single `start_cell` (`channel_search.rs:17-37`, `search_cell_corridor` at line 76 `VecDeque::from([start_cell])`).

**Control-flow trace:** `Connected` query result → single-pair corridor BFS on `(0, 2)` → `None` corridor → `NavmeshSearchResult::not_found`.

## Counterevidence Checked

- Builtin fixture packs use non-overlapping interior points; overlap is not rejected at validation.
- `Polyanya` may still find a path via triangulation, but endorsed TRA*/ChannelSearch/TA* lanes fail.
- `path_is_walkable` uses all containing cells; this is separate from corridor cell selection.
- Strongest false-positive reason: callers never use overlapping cells — rejected because validation permits them and the query test explicitly covers this topology.

## Suggested Next Step

Either return the connected containing-cell pair from `query` (or all viable pairs) and seed corridor search from a cell that reaches the goal, or run multi-source corridor BFS from all `locate_cells(start)` entries. Extend the overlap regression test to assert `ChannelSearch` and `PreparedTRAStar` find a path.

## Agent Handoff

After working this report, preserve the original finding body. Update line 2 `DEVANA-STATE: ...` and the final `DEVANA-SUMMARY:` status/priority/confidence prefix. Use one of: `open`, `fixed`, `invalid`, `stale`, `duplicate`, `wontfix`. Keep `DEVANA-KEY:` stable unless the same finding moved. Add dated notes below with evidence checked.

## Status Notes

- 2026-06-27: open by Devana. Initial report written from static source inspection across all nine trails (`--all`).
- 2026-06-27: fixed. Resolved by commit "Return connected containing-cell pair from navmesh query". `Navmesh::query` now returns the connected containing-cell pair discovered by the multi-source BFS (`connected_cell_pair`), so the reported `start_cell` is one that actually reaches `goal_cell`. On the counterexample topology `query` now returns `Connected { start_cell: 1, goal_cell: 2 }` (was `0, 2`), and corridor search seeds from cell 1, which has the portal to the goal. Regression test `navmesh_pathfinders_use_connected_overlap_cells_from_query` (tests/channel_search_v0.rs) asserts `ChannelSearch`, `TAStar`, and `PreparedTRAStar` all find a path on this exact overlap shape; `query_routes_through_overlapping_cell_that_connects_to_goal` now asserts the `(1, 2)` pair. All pass.

DEVANA-KEY: src/navmesh/mod.rs:234-238 | navmesh-overlap-search-false-negative
DEVANA-SUMMARY: fixed | P1 | high | Overlapping navmesh cells can yield query Connected while TRA*/ChannelSearch/TA* corridor search false-negatives on the first returned cell index.