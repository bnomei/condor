DEVANA-FINDING: v1
DEVANA-STATE: wontfix | P2 | high | security=no
DEVANA-KEY: src/navmesh/mod.rs:577-603 | dynamic-navmesh-stale-prepared

# Dynamic navmesh updates do not invalidate held prepared pathfinder snapshots

## Finding

`DynamicNavmeshState::apply_update` sets `prepared_stale = true` but does not affect previously built `PreparedTRAStar`, portal-transition caches, or other `PreparedNavmesh` values. Those objects embed a navmesh snapshot and cache keys from preprocess time. Searching on a held prepared object after `apply_update` (portal disable, cell disable with index remap) returns paths against stale topology while `state.materialize()?.query()` reports the updated outcome.

## Violated Invariant Or Contract

After a dynamic navmesh update that marks `prepared_stale()`, any prepared pathfinder built from a prior materialization must not be used for routing decisions unless rebuilt. The stale flag is advisory only; prepared objects have no link to `DynamicNavmeshState` and no guard on `search()`.

## Oracle

`DynamicPreparedNavmeshQuery::run` always materializes and rebuilds (`navmesh/mod.rs:731-735`), and tests assert stale transitions via metadata. Fixture `connected-to-no-path-disable-portal` in `fixtures/dynamic_navmesh_update_pack_v0.toml` expects no path after portal disable. Manual hold-and-query bypasses the helper.

## Counterexample

1. `prepared = TRAStarBuilder.preprocess(&state.materialize()?)`.
2. `state.apply_update(set_portal_enabled("left", "right", false))` → `prepared_stale() == true`; `prepared` unchanged.
3. `prepared.search(query)` → path found using pre-update portal topology.
4. `state.materialize()?.query(query)` → `NoPath`.

Cell-disable updates additionally remap materialized indices, invalidating portal cache keys keyed by old cell indices.

## Why It Might Matter

Dynamic navmesh workflows that cache prepared objects across simulation ticks can route agents through disabled portals or wrong cell indices, contradicting raw navmesh queries and trace-pack oracles.

## Proof

**Cache-persistence sequence:** BUILD prepared → WRITE `apply_update` (stale flag only) → READ `prepared.search` (stale topology) vs oracle `materialize().query` (current topology).

## Counterevidence Checked

- `DynamicPreparedNavmeshQuery::run` is the safe path and clears stale after rebuild.
- `prepared_stale()` is public and documented in README, but prepared types do not check it.
- Strongest false-positive reason: callers always rebuild via the helper — rejected because prepared objects are independently held and searchable with no enforcement.

## Suggested Next Step

Tie prepared objects to a generation counter on `DynamicNavmeshState`, or document and assert in `PreparedNavmesh::search` that callers must rebuild when stale. Add a regression test: preprocess, apply_update, search on held prepared vs materialized query.

## Agent Handoff

After working this report, preserve the original finding body. Update line 2 `DEVANA-STATE: ...` and the final `DEVANA-SUMMARY:` status/priority/confidence prefix. Use one of: `open`, `fixed`, `invalid`, `stale`, `duplicate`, `wontfix`. Keep `DEVANA-KEY:` stable unless the same finding moved. Add dated notes below with evidence checked.

## Status Notes

- 2026-06-27: triaged as wontfix (by design), with documentation hardened and a characterization test added. A `PreparedNavmesh` is an immutable snapshot taken at `preprocess` time, deliberately detached from `DynamicNavmeshState` — the lane is documented as "rebuild-only" (README §Dynamic Navmesh Update) and the safe path is `DynamicPreparedNavmeshQuery::run`, which always re-materializes and rebuilds. The reported "violated invariant" ("held prepared must not be used unless rebuilt") is a usage contract the library cannot enforce on a detached value, not a code defect; `prepared_stale()` is the advisory signal for it. Crucially there is no corruption: `NavmeshQuery` is point-based and resolved entirely within the snapshot, so a held prepared object's results are stale-but-self-consistent, never routed through a remapped index. Tying prepared objects to a generation counter / back-reference was rejected as it contradicts the intended snapshot architecture and would broaden the public API. Closed the gap that made this look enforceable: added snapshot/rebuild doc comments to the `PreparedNavmesh` trait (src/navmesh/prepared.rs) and to `DynamicNavmeshState::prepared_stale`/`apply_update` (src/navmesh/mod.rs), and added characterization test `held_prepared_snapshot_keeps_pre_update_topology_until_rebuilt` (tests/dynamic_navmesh_rebuild_query_v0.rs) pinning that a held snapshot keeps the pre-update Connected result while `materialize().query()` and the rebuild helper return the post-update NoPath. clippy and `cargo doc` are clean.

DEVANA-KEY: src/navmesh/mod.rs:577-603 | dynamic-navmesh-stale-prepared
DEVANA-SUMMARY: wontfix | P2 | high | Prepared TRA* objects keep stale navmesh topology after DynamicNavmeshState updates because only a flag is set, not the cached prepared snapshot.