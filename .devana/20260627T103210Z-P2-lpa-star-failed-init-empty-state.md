DEVANA-FINDING: v1
DEVANA-STATE: fixed | P2 | medium | security=no
DEVANA-KEY: src/algorithms/lifelong_planning_astar.rs:202-210 | lpa-star-failed-init-empty-state

# LPA* accepts incremental updates after failed initialize but cannot replan

## Finding

`LifelongPlanningAStar::initialize` clears `g_costs`, `rhs_costs`, and the queue, then returns early with `not_found` when start/goal is out of bounds or unwalkable — without allocating the per-cell `g`/`rhs` vectors. Subsequent `update_cell` / `update_cost` calls mutate the grid and invoke `update_vertex`, which no-ops because `search_state_is_ready()` is false. `replan()` then always returns `not_found`, even if updates would have restored a valid path.

## Violated Invariant Or Contract

After `GridReplanner::initialize`, incremental `update_cell` followed by `replan()` should converge when obstacles change to make a previously invalid configuration searchable. The replanner should either fully initialize search state or reject further incremental updates until `initialize` is called again.

## Oracle

`search_state_is_ready` requires `g_costs.len() == cell_count` (`lifelong_planning_astar.rs:54-57`). Contrast the valid path where `initialize` allocates `g`/`rhs` before reporting no path on an unwalkable bridge, after which `update_cell` + `replan` works (`reopening_the_start_restores_the_path` test pattern). `DStarLite` delegates to the same implementation.

## Counterexample

1. `initialize(grid, req)` where `req.start` is blocked → early return at lines 208-210; `g_costs` and `rhs_costs` remain empty.
2. `update_cell(start, Open)` unblocks the start → `update_vertex` returns immediately (search state not ready).
3. `replan()` → `compute_shortest_path` returns `None` at line 138-140 → `not_found`.

A second `initialize` would succeed, but the trait contract does not require it and callers following the update-then-replan loop stay stuck.

## Why It Might Matter

Dynamic replanning integrations that treat the first `not_found` as "no path yet" and apply obstacle updates before replanning get permanently stuck on LPA*/D* Lite when the initial endpoints were temporarily invalid.

## Proof

**State transition mismatch:** `initialize` (failed) → empty `g`/`rhs` → `update_cell` (no-op vertex update) → `replan` (not_found) — invalid lifecycle with no recovery path except re-`initialize`.

## Counterevidence Checked

- Batched `update_cell` + `replan` after a successful init that allocated `g`/`rhs` works per trace packs.
- Strongest false-positive reason: callers always re-initialize on failure — not encoded in trait docs or enforcement.

## Suggested Next Step

On failed-init early returns, either allocate zeroed `g`/`rhs` before returning (so incremental updates can boot the queue), or return a distinct outcome and document that `initialize` must be retried. Add a regression test: blocked start at init, unblock via `update_cell`, expect `replan` to find a path.

## Agent Handoff

After working this report, preserve the original finding body. Update line 2 `DEVANA-STATE: ...` and the final `DEVANA-SUMMARY:` status/priority/confidence prefix. Use one of: `open`, `fixed`, `invalid`, `stale`, `duplicate`, `wontfix`. Keep `DEVANA-KEY:` stable unless the same finding moved. Add dated notes below with evidence checked.

## Status Notes

- 2026-06-27: open by Devana. Initial report written from static source inspection across all nine trails (`--all`).
- 2026-06-27: confirmed and fixed. `initialize` cleared `g_costs`/`rhs_costs` and returned `not_found` on an unwalkable endpoint before allocating them, so `search_state_is_ready()` stayed false and every later `update_vertex` no-opped — `replan()` was stuck on `not_found` with no recovery but a fresh `initialize`. Moved the per-cell allocation above the walkability check and now seed the start (rhs=0, queue push, `compute_shortest_path`) whenever the start is walkable, even if the goal is unwalkable. A failed init therefore leaves a bootable search state: unblocking the start (or goal) via `update_cell`/`update_cost` and calling `replan()` recovers. Added regression tests `unblocking_a_start_blocked_at_init_recovers_via_update_then_replan` and `unblocking_a_goal_blocked_at_init_recovers_via_update_then_replan`. Also exercised through `DStarLite` (delegates to the same impl); `dynamic_replanning_v0`, the LPA* unit tests, and clippy all pass.

DEVANA-KEY: src/algorithms/lifelong_planning_astar.rs:202-210 | lpa-star-failed-init-empty-state
DEVANA-SUMMARY: fixed | P2 | medium | LPA* leaves empty g/rhs after failed initialize, so update_cell plus replan cannot recover even when obstacles are fixed.