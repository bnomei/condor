DEVANA-FINDING: v1
Priority: P2 | Confidence: medium | Security-sensitive: no | Status: fixed
Location: src/algorithms/tra_star.rs:1038-1050, src/navmesh/corridor.rs:44-47, src/navmesh/prepared.rs:143-144 | Slug: tra-star-portal-cache-key

# TRA* waypoint cache keys omit portal identity when multiple portals share a cell pair

## Finding

Prepared TRA* waypoint LRU caches key entries only by `(from_cell, to_cell)`. `NavmeshCorridor::from_cells` selects the first matching portal between a cell pair, while `StaticPreparedNavmesh::portal_lookup` uses last-insert-wins for duplicate pairs. Cached waypoint midpoints can therefore disagree with the corridor portal used for funnel/string-pull.

## Violated Invariant Or Contract

For each corridor step `cells[i] → cells[i+1]`, cached waypoint midpoints must correspond to `corridor.portals[i]`. Cache keys must distinguish multiple portals between the same ordered cell pair.

## Oracle

`Navmesh::validate()` does not enforce one portal per cell pair. Corridor construction uses `.find()` (first match); prepared lookup uses `BTreeMap::insert` overwrite (last match).

## Counterexample

Valid navmesh with two portals between cells 0 and 1 on different boundary segments. Portal P0 listed first, P1 listed second. Corridor step 0→1 uses P0; `lookup_or_insert_waypoint(0, 1)` inserts midpoint of P1 via `portal_between`. Subsequent cache hits serve wrong geometry, potentially failing `path_is_walkable` or returning `not_found`.

## Why It Might Matter

Wide passages modeled with multiple portal records (allowed by validation) can produce inconsistent TRA* waypoint seeds and false no-path results on prepared navmesh queries.

## Proof

**Contract mismatch:** `corridor.rs` first-wins portal selection vs `prepared.rs` last-wins `portal_lookup` vs cache key `(from_cell, to_cell)` only.

**Dataflow trace:** `search` → `midpoint_seed_from_*` → `lookup_or_insert_waypoint(0,1)` → cache hit bypasses corridor portal.

## Counterevidence Checked

`PreparedTRAStarPortalTransitionCache` uses first-portal `or_insert` and aligns with corridor `.find()`. Shipped fixtures use at most one portal per cell pair. `DynamicPreparedNavmeshQuery::run` rebuilds prepared state from fresh snapshots.

## Suggested Next Step

Reject duplicate cell-pair portals at `validate()`, or include portal index/segment identity in cache keys and align `portal_between` with corridor selection.

## Agent Handoff

After working this report, preserve the original finding body. Update line 2 `Status: ...` and the final `DEVANA-SUMMARY:` status. Use one of: `open`, `fixed`, `invalid`, `stale`, `duplicate`, `wontfix`. Add dated notes below with the evidence checked.

## Status Notes

- 2026-06-25: open by Devana. Initial report written from static source inspection.
- 2026-06-26: fixed. Root-caused the three-way disagreement: `NavmeshCorridor::from_cells` uses first-portal `.find()`, `PreparedTRAStarPortalTransitionCache::from_prepared` already uses first-wins `or_insert_with`, but `StaticPreparedNavmesh::portal_lookup` used last-insert-wins `BTreeMap::insert`. That made `portal_between` (and the adaptive LRU waypoint cache keyed on it) seed from a different portal than the corridor traverses. Changed `portal_lookup` to first-wins via `entry().or_insert(portal)`, so all portal selection — corridor, portal_between, both TRA* caches — agrees on the first portal, leaving the `(from_cell, to_cell)` cache key unambiguous. Added inline test `portal_between_selects_same_portal_as_corridor_for_duplicate_pair`; existing TRA*/prepared-navmesh suites still pass.

DEVANA-KEY: src/algorithms/tra_star.rs:1038-1050 | P2 | tra-star-portal-cache-key
DEVANA-SUMMARY: Status=fixed | P2 medium src/algorithms/tra_star.rs:1038-1050 - TRA* waypoint LRU caches key only cell pairs while corridor and portal_lookup disagree on which portal connects duplicate pairs.