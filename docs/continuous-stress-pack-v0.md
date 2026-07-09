# Continuous Stress Pack v0

Condor-owned polygonal stress corpus for **G-CONT-STRESS** (see
`docs/ROADMAP.md`).

## Purpose

The starter pack (`polygon-scene-pack-v0-alpha`) is smoke-sized. This stress pack
adds small but discriminating families so VisibilityGraph, Topological Fracture
Search, and repeated-query preprocess can be compared honestly.

## Loader

```rust
use condor::{PolygonScenePackKind, load_polygon_scene_stress_pack};

let pack = load_polygon_scene_stress_pack().expect("stress pack loads");
assert_eq!(pack.pack_id, PolygonScenePackKind::Stress.pack_id());
```

Manifest: `fixtures/polygon_scene_stress_pack_v0.toml`  
Pack id: `polygon-scene-stress-pack-v0-alpha`

## Families

| Family | Intent |
| --- | --- |
| `macro-boulder-open` | Few large obstacles, long free space (TFS thesis) |
| `u-trap-arena` | Concave U local-minimum pressure |
| `pillar-forest` | Many small obstacles / vertex density |
| `repeated-query-static` | Shared geometry, multiple goals (SPM lane) |
| `stress-no-path` | Boundary-separator proofs |

## Provenance

All scenes are Condor-authored. Witness costs and paths were frozen from
`VisibilityGraph` on the same geometry; they are not third-party assets.
