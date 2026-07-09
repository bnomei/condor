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

1. **Helps (sketch):** On macro / U-trap maps, TFS often expands few fracture nodes
   while matching VG cost — consistent with the rubber-band thesis on *these* sizes.
2. **Hurts / honesty:** Pillar forests raise VG construction complexity; TFS still
   matches cost but this pack is the **anti-propaganda** family: do not claim TFS
   always “wins.” Wall-clock Criterion on stress remains capture-only / synthetic
   until recaptured.
3. **SPM:** Repeated-query family now has ≥4 goals on shared boulder geometry for
   preprocess-once storytelling (still capture-only SPM lane).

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
