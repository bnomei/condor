# Continuous Story Depth — Where TFS Helps / Hurts (v0)

Corpus **S3**. Pack: `fixtures/polygon_scene_stress_pack_v0.toml`
(`polygon-scene-stress-pack-v0-alpha`, 17 scenes).

Exact solvers: `VisibilityGraph` (VG) and `TopologicalFractureSearch` (TFS).
On every exact scene, **path costs match** (see `tests/story_continuous_depth_v0.rs`
and `tests/polygon_scene_stress_pack_v0.rs`).

## Family map

| Family | Intent | S3 depth |
| --- | --- | --- |
| `macro-boulder-open` | TFS thesis: few huge obstacles | + `macro-boulder-triple` |
| `u-trap-arena` | Concave local minimum | + `u-trap-deep` |
| `pillar-forest` | **Anti-thesis**: many small obstacles / verts | + dense-v2, dense-v3 |
| `poly-slalom` | Ordered detours | + `slalom-three` |
| `repeated-query-static` | Shared geometry, multiple goals (SPM later) | + south/east goals |
| `stress-no-path` | Separator proofs | unchanged |

## Inspect snapshot (representative)

From offline VG/TFS runs when freeezing witnesses:

| Scene | VG visited | TFS visited | Note |
| --- | ---: | ---: | --- |
| pillar-forest-dense-v3 | 50 | 4 | denser verts; costs match |
| macro-boulder-triple | 10 | 5 | macro thesis sketch |
| u-trap-deep | 10 | 2 | fracture escapes U |
| slalom-three | 8 | 6 | ordered detours |

## Candid conclusions

1. **Expansion (inspect):** On macro / U-trap maps, TFS often expands few fracture
   nodes while matching VG cost — rubber-band-friendly on *these* sizes.
2. **Wall-clock (2026-07 Criterion):** VG is faster on macro, U-trap, slalom,
   repeated-query, and no-path (**13/17**). TFS is faster on **all pillar-forest**
   scenes (**4/4**). Default portfolio pick remains VG; TFS has a dense-obstacle
   latency niche. See `docs/tfs-engineering-baseline-keep-v0.md`.
3. **SPM:** Repeated-query family has ≥4 goals on shared boulder geometry.
   Capture: `cargo run --example capture_continuous_shortest_path_map_report -- stress`
   → `artifacts/benchmark-reports/continuous-shortest-path-map-polygon-scene-stress-pack-v0-alpha.json`
   (still capture-only; Criterion SPM deferred).

## Non-claims

- Not city-scale continuous maps.
- Not a substitute for real Criterion standings.
- Not Moving AI / Iron Harvest geometry.

## Commands

```sh
cargo test --test story_continuous_depth_v0
cargo test --test polygon_scene_stress_pack_v0
cargo run --example capture_benchmark_report -- continuous-stress topological-fracture-search
```
