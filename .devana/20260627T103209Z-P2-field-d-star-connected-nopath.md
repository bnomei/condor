DEVANA-FINDING: v1
DEVANA-STATE: fixed | P2 | high | security=no
DEVANA-KEY: src/algorithms/field_d_star.rs:83-88 | field-d-star-connected-nopath

# Field D* returns NoPath when interpolated grid query reports Connected

## Finding

`FieldDStar::solve` treats `query_interpolated_grid` returning `Connected` as a promise that `shortest_interpolated_path` will succeed. On weighted grids with off-center endpoints and a blocked interior cell, cell-level BFS reports connectivity but the restricted candidate graph (start, goal, and axis-aligned cell-center hops) cannot reach the goal. The `Connected` branch then returns `InterpolatedSearchResult::not_found` instead of a fallback or partial path.

## Violated Invariant Or Contract

When `query_interpolated_grid` returns `Connected` for the same grid and request, `FieldDStar::solve` should not return `NoPath` without exhausting documented fallback tiers. The `FieldDStar` optimality contract documents suboptimal `Found` paths, not false negatives after a `Connected` precheck.

## Oracle

`query_interpolated_grid` in `src/replanning.rs` and the `Connected` branch in `FieldDStar::solve` (`field_d_star.rs:83-88`). Shipped interpolated fixtures use cell-center coordinates (`n+0.5`), which mask this gap.

## Counterexample

3×3 grid with `(1,1)` blocked; all other cells open. Request `start=(0.2, 0.2)`, `goal=(2.8, 2.8)`:

1. `interpolated_point_to_cell` maps to cells `(0,0)` and `(2,2)`; both walkable.
2. `interpolated_cells_connected` BFS detours around `(1,1)` → `Connected`.
3. `shortest_interpolated_path`: direct start↔goal edge samples midpoint in blocked `(1,1)` → rejected.
4. Cell centers sit at `n+0.5`; start/goal at `0.2`/`2.8` are not axis-aligned with any center within `EPSILON`, so no center edges attach.
5. Dijkstra on the candidate graph leaves goal distance infinite → `None` → `not_found(0)`.

## Why It Might Matter

Interpolated replanning callers that gate on `query_interpolated_grid` before invoking `FieldDStar` see contradictory outcomes: connectivity oracle says reachable, solver says no path. Dynamic replan traces with boundary-near endpoints on weighted grids can fail silently.

## Proof

**Dataflow trace:** `query_interpolated_grid` → `Connected` → `shortest_interpolated_path` → `axis_aligned` rejects off-center-to-center edges → `None` → `InterpolatedSearchResult::not_found`.

**Counterexample value:** `start=(0.2,0.2)`, `goal=(2.8,2.8)` on 3×3 grid with center cell blocked.

## Counterevidence Checked

- `NoPath` branch correctly chains `best_fallback` then `best_partial`; bug is isolated to the `Connected` branch.
- Documented approximation covers suboptimal `Found`, not `NoPath` after `Connected`.
- Strongest false-positive reason: API expects cell-center endpoints only — rejected because `InterpolatedSearchRequest` accepts arbitrary in-cell `Point2` with no enforcement.

## Suggested Next Step

On `Connected` with `shortest_interpolated_path` returning `None`, fall through to `best_fallback_interpolated_path` / `best_partial_interpolated_path`, or widen the candidate graph to admit boundary-adjacent hops. Add a regression test with off-center endpoints around a blocked center cell.

## Agent Handoff

After working this report, preserve the original finding body. Update line 2 `DEVANA-STATE: ...` and the final `DEVANA-SUMMARY:` status/priority/confidence prefix. Use one of: `open`, `fixed`, `invalid`, `stale`, `duplicate`, `wontfix`. Keep `DEVANA-KEY:` stable unless the same finding moved. Add dated notes below with evidence checked.

## Status Notes

- 2026-06-27: open by Devana. Initial report written from static source inspection across all nine trails (`--all`).
- 2026-06-27: confirmed and fixed. Reproduced the counterexample (3×3 grid, center (1,1) blocked, start=(0.2,0.2), goal=(2.8,2.8)): `FieldDStar::initialize` returned `NoPath { visited_nodes: 0 }` while cell BFS reports Connected. Root cause is the restricted candidate graph, not the `Connected` branch's lack of a fallback — note the report's primary suggestion (fall through to `best_fallback`/`best_partial`) would NOT help, because both early-return `None` when `interpolated_cells_connected` is true. Took the "widen the candidate graph" path instead: added anchor edges in `candidate_edge_allowed` joining the start and goal to the center of their own containing cell (the anchor segment stays inside one walkable cell, so its cost is well defined), letting off-center endpoints attach to the axis-aligned center lattice. Updated the `FieldDStar`/`shortest_interpolated_path` optimality-contract docs to describe the anchor edges. Added regression test `field_d_star_finds_path_for_off_center_endpoints_around_blocked_center` (tests/field_d_star_fallback_v0.rs). All FieldDStar tests (fallback/partial/moving-goal/trace-pack), clippy, and the doctest pass.

DEVANA-KEY: src/algorithms/field_d_star.rs:83-88 | field-d-star-connected-nopath
DEVANA-SUMMARY: fixed | P2 | high | Field D* can return NoPath after query_interpolated_grid reports Connected when off-center endpoints cannot reach cell centers on the restricted graph.