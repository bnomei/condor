DEVANA-FINDING: v1
Priority: P2 | Confidence: high | Security-sensitive: no | Status: fixed
Location: src/grid/mod.rs:158-161 | Slug: grid-block-resets-cost

# Blocking a cell permanently resets custom traversal cost on reopen

## Finding

`Grid::set_cell(point, Cell::Blocked)` writes `traversal_costs[index] = 1`. Reopening the cell with `set_cell(point, Cell::Open)` does not restore the previous custom weight. Dynamic replanners route `update_cell` through `set_cell`, so block/unblock cycles silently drop weighted terrain.

## Violated Invariant Or Contract

Weighted grid correctness (`docs/correctness-oracle-v0.md`) judges optimality by cumulative traversal cost. A cell's walkable traversal cost should remain part of the cost model across temporary blocks unless explicitly changed.

## Oracle

Set `traversal_cost = 5`, block cell, reopen cell; `traversal_cost(point)` should still be 5. Actual value is 1.

## Counterexample

```text
set_traversal_cost((1,0), 5)
set_cell((1,0), Blocked)   // forces cost to 1 internally
set_cell((1,0), Open)      // cost stays 1
```
Subsequent `Dijkstra` / `DStarLite` / `FieldDStar` searches use wrong cost substrate.

## Why It Might Matter

Dynamic environments that temporarily block cells (construction zones, closing doors) permanently corrupt weighted maps, producing wrong optimal paths and wrong `stats.path_cost`.

## Proof

**Dataflow trace:** `set_cell(..., Blocked)` → `traversal_costs[index] = 1` (line 160). Reopen to `Open` only sets `cells[index]`; no cost restoration.

**Counterexample value:** custom cost 5, block then reopen same cell.

## Counterevidence Checked

`set_traversal_cost` on blocked cells returns false (tested). LPA* reopen tests use uniform grids. Interpolated traces change costs via explicit `cost_updates`, not block/reopen of weighted cells.

## Suggested Next Step

Preserve pre-block traversal cost in a side table, or only reset cost when blocking if no prior custom weight existed. Document if intentional and expose explicit cost-restore API.

## Agent Handoff

After working this report, preserve the original finding body. Update line 2 `Status: ...` and the final `DEVANA-SUMMARY:` status. Use one of: `open`, `fixed`, `invalid`, `stale`, `duplicate`, `wontfix`. Add dated notes below with the evidence checked.

## Status Notes

- 2026-06-25: open by Devana. Initial report written from static source inspection.
- 2026-06-26: fixed. Confirmed `set_cell(.., Blocked)` wrote `traversal_costs[index] = 1` and reopening never restored the prior weight. Since `traversal_cost()` already gates on `is_walkable` (returns `None` for blocked cells), the stored weight of a blocked cell is never exposed, so the reset was unnecessary and lossy. Removed the reset so custom weights survive block/reopen cycles. Verified the only direct consumer of stored costs (`hpastar::ensure_uniform_traversal_costs`) goes through the gated `traversal_cost()`, so no stale weight leaks while blocked. Added regression test `blocking_and_reopening_preserves_custom_traversal_cost`; weighted_cost_fixture_pack_v0 still passes.

DEVANA-KEY: src/grid/mod.rs:158-161 | P2 | grid-block-resets-cost
DEVANA-SUMMARY: Status=fixed | P2 high src/grid/mod.rs:158-161 - Blocking then reopening a grid cell silently resets custom traversal cost to 1, breaking weighted search after dynamic block cycles.