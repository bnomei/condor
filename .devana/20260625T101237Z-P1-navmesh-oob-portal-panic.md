DEVANA-FINDING: v1
Priority: P1 | Confidence: high | Security-sensitive: no | Status: fixed
Location: src/navmesh/mod.rs:245-261 | Slug: navmesh-oob-portal-panic

# Navmesh query panics on out-of-bounds portal cell indices

## Finding

`Navmesh::cells_connected` indexes `seen[neighbor]` without verifying that `neighbor` is within `cells.len()`. When a navmesh is constructed via `Navmesh::new` without calling `validate()`, a portal referencing a missing cell index causes a panic during `Navmesh::query` and any `NavmeshPathfinder::search` that calls it.

## Violated Invariant Or Contract

Public navmesh query APIs should return structured outcomes (`InvalidStart`, `InvalidGoal`, `NoPath`, or `not_found`) rather than abort the process on malformed topology. `tests/public_invalid_input_boundaries_v0.rs` establishes that public surfaces must not panic on invalid input.

## Oracle

`Navmesh::validate()` rejects out-of-bounds portal indices at lines 154-156, implying callers are expected to validate — but `Navmesh::new` does not enforce this, and prepared builders are not the only public entry path.

## Counterexample

Build a navmesh with two valid cells and one portal where `right_cell = 99`. Skip `validate()`. Call `navmesh.query(NavmeshQuery::new(start, goal))`. BFS reaches `neighbor = 99` and panics indexing `seen[99]`.

## Why It Might Matter

Any integration that constructs navmeshes programmatically (procedural generation, external importers) and queries before validating can crash the host process. ChannelSearch, TAStar, Polyanya, and raw `Navmesh::query` all share this path.

## Proof

**Control-flow trace:** `NavmeshPathfinder::search` → `navmesh.query` → `cells_connected` → `neighbors()` returns raw `portal.right_cell` → `seen[neighbor] = true` panics when `neighbor >= cells.len()`.

**Counterexample value:** `portal.right_cell = cells.len() + 1` with otherwise valid geometry.

## Counterevidence Checked

`PreparedNavmeshBuilder::preprocess`, `StaticPreparedNavmeshBuilder`, and `DynamicNavmeshState::new` call `validate()` before use. Fixture loaders in tests validate before querying. Panic is reachable only on the direct `Navmesh::new` + query path without validation.

## Suggested Next Step

Bounds-check `neighbor` in `cells_connected` before indexing `seen`, or document and enforce that `query` requires prior `validate()` with a debug assertion. Add a `catch_unwind` boundary test mirroring `public_invalid_input_boundaries_v0.rs` for malformed portal indices.

## Agent Handoff

After working this report, preserve the original finding body. Update line 2 `Status: ...` and the final `DEVANA-SUMMARY:` status. Use one of: `open`, `fixed`, `invalid`, `stale`, `duplicate`, `wontfix`. Add dated notes below with the evidence checked.

## Status Notes

- 2026-06-25: open by Devana. Initial report written from static source inspection.
- 2026-06-26: fixed. Confirmed `cells_connected` indexed `seen[neighbor]` with raw portal indices from `neighbors()`, which can exceed `cells.len()` when a navmesh is built via `Navmesh::new` without `validate()`. Added a bounds guard (`neighbor >= seen.len() || seen[neighbor]`) so out-of-bounds neighbors are skipped, yielding a structured `NoPath` outcome instead of a panic. Added regression test `query_does_not_panic_on_out_of_bounds_portal_indices` in tests/navmesh_foundation_v0.rs (passes).
- 2026-06-27: reopened after verification. Raw `Navmesh::query` is guarded, but the public `ChannelSearch`/`TAStar` path still performs a second unguarded corridor BFS after a successful query. With a valid portal that makes `query` return `Connected` plus an additional out-of-bounds portal on the same cell, `search_cell_corridor` indexes `seen[neighbor]` without `neighbor < seen.len()` and can still panic on a navmesh built via `Navmesh::new` without validation.
- 2026-06-27: fixed. Hardened `search_cell_corridor`, prepared TRA* corridor search, and the public `PreparedNavmesh::cells_connected` default with start/goal and neighbor bounds checks before indexing traversal arrays. Added regression test `channel_and_ta_search_ignore_out_of_bounds_portal_neighbors`, which builds a navmesh with one valid portal and one out-of-bounds portal and confirms ChannelSearch and TAStar both return a found path without panicking.

DEVANA-KEY: src/navmesh/mod.rs:245-261 | P1 | navmesh-oob-portal-panic
DEVANA-SUMMARY: Status=fixed | P1 high src/navmesh/mod.rs:245-261 - Unvalidated navmesh portal indices can panic during BFS connectivity checks instead of returning a structured no-path or error outcome.
