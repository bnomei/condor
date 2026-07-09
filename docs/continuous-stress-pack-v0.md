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
| `pillar-forest` | Many small obstacles / vertex density (**anti-thesis**) |
| `poly-slalom` | Ordered multi-obstacle detours (S3) |
| `repeated-query-static` | Shared geometry, multiple goals (SPM lane) |
| `stress-no-path` | Boundary-separator proofs |

S3 depth: 17 scenes total. See `docs/story-continuous-tfs-v0.md`.

## Provenance

All scenes are Condor-authored. Witness costs and paths were frozen from
`VisibilityGraph` on the same geometry; they are not third-party assets.

## Reports and honesty

- Capture path: `cargo run --example capture_benchmark_report -- continuous-stress [visibility-graph|topological-fracture-search]`
- Seed helper: `cargo run --example seed_continuous_stress_reports` writes deterministic
  placeholder timing slopes for CI/docs when wall-clock Criterion has not been run.
- Scorecard/tracker treat stress rows as **capture-only** until real Criterion estimates
  replace seed timings. Path-cost consistency and pack identity are still real and usable
  for correctness portfolio validation.

## Criterion (optional wall-clock)

```sh
cargo bench --bench baseline
cargo run --example capture_benchmark_report -- continuous-stress visibility-graph
cargo run --example capture_benchmark_report -- continuous-stress topological-fracture-search
```
