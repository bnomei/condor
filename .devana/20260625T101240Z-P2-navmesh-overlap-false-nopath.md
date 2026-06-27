DEVANA-FINDING: v1
Priority: P2 | Confidence: high | Security-sensitive: no | Status: fixed
Location: src/navmesh/mod.rs:186-188,224-241 | Slug: navmesh-overlap-false-nopath

# Navmesh query returns false NoPath when overlapping cells disagree on connectivity

## Finding

`Navmesh::query` resolves start and goal cells via `locate_point`, which returns only the first containing cell from `locate_cells`. When multiple cells overlap at a point and only a later-listed cell connects to the goal, `cells_connected` from the first cell returns false and `query` reports `NoPath`, even though routing through another containing cell is valid.

## Violated Invariant Or Contract

Within the same module, `segment_is_walkable` and `path_is_walkable` use `locate_cells` (all containing cells), while `query` uses `locate_point` (first only). A point inside navmesh coverage should be routable if any containing cell connects to the goal.

## Oracle

`Navmesh::validate()` does not forbid overlapping cells. Geometric connectivity through any containing cell should be sufficient for `Connected`.

## Counterexample

Cell A (index 0): square [0,2]×[0,2], no portals. Cell B (index 1): same region, portal to goal cell C. Query start at (1,1) in overlap, goal in C. `locate_point` → 0; `cells_connected(0, C)` → false → `NoPath`. Cell B would connect.

## Why It Might Matter

Overlapping navmesh cells are not rejected at validation time. Integrations with layered or overlapping cell definitions get false no-path results from `query` and all navmesh pathfinders that gate on it.

## Proof

**Cross-entry mismatch:** `locate_cells` returns all matches; `locate_point` returns `.into_iter().next()`; `query` uses only `locate_point` for connectivity precheck.

**Counterexample value:** Two overlapping valid cells where only the second connects to goal.

## Counterevidence Checked

Shipped fixtures use non-overlapping cells. `DynamicNavmeshState::new` validates base topology but not disjointness. Prepared query path shares the same `locate_point` semantics.

## Suggested Next Step

Use multi-cell membership for connectivity: BFS from all cells containing start/goal, or pick the connected containing cell with a path to goal.

## Agent Handoff

After working this report, preserve the original finding body. Update line 2 `Status: ...` and the final `DEVANA-SUMMARY:` status. Use one of: `open`, `fixed`, `invalid`, `stale`, `duplicate`, `wontfix`. Add dated notes below with the evidence checked.

## Status Notes

- 2026-06-25: open by Devana. Initial report written from static source inspection.
- 2026-06-26: fixed. Confirmed `query` gated connectivity on `locate_point` (first containing cell) while walkability used `locate_cells` (all). Reworked `query` to collect all containing cells for start and goal and reworked `cells_connected` into a multi-source/multi-target BFS that succeeds if any start cell reaches any goal cell (retaining the report-#1 OOB neighbor guard). The reported `start_cell`/`goal_cell` remain the first containing cell to preserve the public result shape. Prepared queries delegate to base `Navmesh::query`, so they inherit the fix. Added regression test `query_routes_through_overlapping_cell_that_connects_to_goal` (passes); existing invalid/no-path test still passes.
- 2026-06-27: reopened after verification. Raw `query` now returns `Connected`, but it still reports the first containing `start_cell`/`goal_cell` rather than a connected containing-cell pair. Public pathfinders consume those returned IDs: `ChannelSearch`/`TAStar` call `search_cell_corridor(navmesh, start_cell, goal_cell)`, and prepared TRA* calls `search_prepared_cell_corridor` with the same query result. In the original overlap shape (cell 0 overlaps start, cell 1 overlaps start and connects to goal), the query reports `Connected { start_cell: 0, ... }`; the follow-on corridor search from cell 0 can still fail and return not-found.
- 2026-06-27: fixed. Reworked `Navmesh::query` connectivity to return the connected containing-cell pair discovered by the multi-source BFS instead of only a boolean, so downstream pathfinders receive a start cell that actually reaches the reported goal cell. Strengthened `query_routes_through_overlapping_cell_that_connects_to_goal` to assert `Connected { start_cell: 1, goal_cell: 2 }` and added `navmesh_pathfinders_use_connected_overlap_cells_from_query` covering ChannelSearch, TAStar, and prepared TRA* on the same overlapping-cell shape.

DEVANA-KEY: src/navmesh/mod.rs:186-188,224-241 | P2 | navmesh-overlap-false-nopath
DEVANA-SUMMARY: Status=fixed | P2 high src/navmesh/mod.rs:186-188 - Overlapping navmesh cells can yield false NoPath because query uses first containing cell only while walkability checks consider all containing cells.
