DEVANA-FINDING: v1
Priority: P2 | Confidence: medium | Security-sensitive: no | Status: fixed
Location: src/navmesh/adapter.rs:59-78,154-177,263-265 | Slug: polyanya-f32-cell-drop

# Polyanya adapter can silently drop cells after f32 coordinate quantization

## Finding

`PolyanyaMeshAdapter::from_navmesh` converts `Point2` (f64) vertices to `Vec2` (f32) via `to_external_vec2`. `triangulate_convex_ring` skips triangles with `area.abs() <= EPSILON` without error. A cell valid in f64 (passes `NavmeshCell::validate`) can produce zero triangles after f32 collapse while `navmesh.query` still reports `Connected`.

## Violated Invariant Or Contract

Every validated navmesh cell in a connected component should be represented in the adapted external mesh. Connectivity oracle and adapted mesh must not diverge.

## Oracle

`navmesh.query == Connected` for start/goal spanning a cell that produces no adapter triangles; `Polyanya.search` should find a walkable path or surface adaptation failure.

## Counterexample

Navmesh cell with vertices near (1e6, 1e6) where f64 area exceeds `1e-9` but f32 vertex quantization collapses corners so all centroid triangles have near-zero f32 area and are skipped. `from_navmesh` returns `Ok` with no triangles for that cell index. `Polyanya.search` returns `not_found` despite `Connected`.

## Why It Might Matter

Large-world-coordinate navmeshes (GIS, simulation units) can pass validation yet fail Polyanya search with false no-path results.

## Proof

**Dataflow trace:** f64 validate passes → `push_vertex`/`to_external_vec2` quantize → `triangulate_convex_ring` skips all triangles → `from_navmesh` succeeds with empty triangle coverage for cell.

**Counterexample value:** cell coordinates ~1e6 with sub-f32-epsilon edge lengths at that magnitude.

## Counterevidence Checked

`NavmeshCell::validate` guards f64 degeneracy only. Shipped fixtures use small coordinates. Adapter does not verify per-cell triangle count after triangulation.

## Suggested Next Step

Validate non-zero triangle coverage per cell after triangulation, or triangulate in f64 and convert with explicit degeneracy errors.

## Agent Handoff

After working this report, preserve the original finding body. Update line 2 `Status: ...` and the final `DEVANA-SUMMARY:` status. Use one of: `open`, `fixed`, `invalid`, `stale`, `duplicate`, `wontfix`. Add dated notes below with the evidence checked.

## Status Notes

- 2026-06-25: open by Devana. Initial report written from static source inspection.
- 2026-06-27: fixed. Confirmed `triangulate_convex_ring` silently skips triangles with `area.abs() <= EPSILON` (computed in f64 over f32-quantized `Vec2` vertices), so a cell that is non-degenerate in f64 can yield zero triangles after f32 collapse while `from_navmesh` returns `Ok`. Added a per-cell coverage check: if `triangulate_convex_ring` returns no triangles, return `PolyanyaMeshAdapterError::DegenerateCell { cell_index }` (whose existing message — "degenerates during mesh adaptation" — fits exactly) instead of dropping the cell. Chose the report's first remediation (validate coverage) over re-triangulating in f64, since the external mesh is f32 regardless. Added regression test `adapter_reports_degenerate_cell_when_f32_quantization_collapses_triangles` using a 0.01 square at (1e6,1e6) that passes `navmesh.validate()` but collapses in f32; existing adapter tests unaffected.

DEVANA-KEY: src/navmesh/adapter.rs:59-78,154-177 | P2 | polyanya-f32-cell-drop
DEVANA-SUMMARY: Status=fixed | P2 medium src/navmesh/adapter.rs:59-78 - Polyanya mesh adapter can silently omit f64-valid cells after f32 quantization, yielding false no-path while navmesh query reports Connected.