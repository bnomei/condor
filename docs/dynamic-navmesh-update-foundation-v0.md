# Dynamic Navmesh Update Foundation V0

This foundation adds a bounded dynamic lane on top of the existing navmesh
substrate. It models availability changes to known cells and known portals by
stable cell ids, then materializes a static `Navmesh` snapshot for normal raw
queries or prepared rebuilds.

It extends exact and practical navmesh routing without replacing those APIs:

- raw queries still use `Navmesh::query`
- prepared queries still rebuild through `PreparedNavmeshBuilder`
- dynamic state owns a base `Navmesh` plus disabled cell and portal sets
- every applied availability update marks existing prepared data stale
- crate-root `DynamicPreparedNavmeshQuery::run` applies ordered updates,
  materializes the current state, rebuilds through the supplied
  `PreparedNavmeshBuilder`, and returns raw and rebuilt-prepared query results
  from that same snapshot
- stale prepared state is cleared only by `DynamicPreparedNavmeshQuery::run`
  after a successful rebuild-backed query

The foundation deliberately does not implement arbitrary polygon edits, mesh
carving, triangulation, tactical scoring, threat fields, local steering, or
in-place prepared repair. A disabled cell removes that cell from the
materialized snapshot. A disabled portal removes connectivity between the two
stable cell ids while leaving both cells in place.

If availability updates disable every cell, the materialized dynamic snapshot
is an empty `Navmesh` and queries return `InvalidStart`. A dynamic base mesh
must still start with at least one cell; only update materialization may produce
an empty snapshot.

The deterministic trace pack lives at
[`fixtures/dynamic_navmesh_update_pack_v0.toml`](../fixtures/dynamic_navmesh_update_pack_v0.toml)
and covers:

- connected-to-no-path through a portal disable
- no-path-to-connected through a portal enable
- no-path-to-connected through a cell enable
- invalid endpoint behavior after a cell disable
- invalid-start behavior after all cells are disabled
- raw and rebuilt-prepared parity after materialization

Regenerate the JSON evidence with:

```sh
cargo run --example capture_dynamic_navmesh_report
```

The report emits each step's update, expected and actual raw result, prepared
stale status, expected and actual rebuilt-prepared result, and rebuild status.
The rebuild status is `rebuilt-from-materialized-snapshot`, which means the
prepared data was discarded and rebuilt after materialization rather than
patched in place.

The benchmark scorecard lists this lane as capture-only, and the stability
matrix lists it as supporting evidence. That is intentional: the public surface
is ready for deterministic availability-update traces and rebuild-backed
prepared requery checks, but it is not an incremental navmesh repair system or a
tactical-routing default.
