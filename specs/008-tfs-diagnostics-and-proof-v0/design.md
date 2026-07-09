# Design: 008-tfs-diagnostics-and-proof-v0

## Objective

Make TFS measurable on continuous stress packs and allow one honest engineering keep/revert (`G-CONT-ORIG`). Proof is evidence-driven; the starter polygon pack alone is known to favor VG and is not sufficient.

## Scope

In scope:
- `TfsDiagnostics` + `inspect()` (or equivalent non-trait-breaking surface)
- metrics useful for keep/revert: fractures, anchors, visited nodes, time, memory proxy
- stress-pack comparison vs VG for cost match where claimed exact
- one bounded engineering keep/revert with a logged decision
- focused tests + short docs

Out of scope:
- SDA* / BIHR / new continuous originals
- new trait instead of `PolygonPathfinder`
- unlimited tuning loops
- scorecard family “where Condor originals win” marketing beyond honest metrics (`G-BENCH` follow-on)

## Reuse Targets

- `TopologicalFractureSearch` / `PolygonPathfinder` in `src/topological_fracture_search.rs` and `src/continuous.rs`
- `load_polygon_scene_stress_pack` from `006`
- `VisibilityGraph` as exact cost baseline
- existing polygon search result / stats patterns

## Validation Plan

- unit/integration tests for diagnostics fields on representative stress scenes
- cost match checks vs VG on exact-cost stress scenes where claimed
- keep/revert decision artifact or doc note after the single engineering cycle
- `cargo fmt --all`
- `cargo clippy --all-targets --all-features -- -D warnings`
