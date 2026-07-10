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
| `pillar-forest` | Many small obstacles / vertex density (**anti-thesis** for VG density; TFS can win latency) |
| `poly-slalom` | Ordered multi-obstacle detours (S3) |
| `repeated-query-static` | Shared geometry, multiple goals (SPM lane) |
| `stress-no-path` | Boundary-separator proofs |

S3 depth: 17 scenes total. See `docs/story-continuous-tfs-v0.md`.

## Provenance

All scenes are Condor-authored. Witness costs and paths were frozen from
`VisibilityGraph` on the same geometry; they are not third-party assets.

## Reports and honesty

- **Status:** scorecard/tracker rows are **covered** with wall-clock Criterion
  estimates checked in (2026-07).
- Capture path: `cargo run --example capture_benchmark_report -- continuous-stress [visibility-graph|topological-fracture-search]`
- Pairwise: `cargo run --example compare_benchmark_reports -- …`
- Seed helper `seed_continuous_stress_reports` remains for **offline/harness
  wiring only** — do not re-promote synthetic slopes over wall-clock artifacts.
- Keep/revert interpretation: `docs/tfs-engineering-baseline-keep-v0.md`.

## Targeted Criterion (recommended)

Full baseline is large. Prefer pack filter:

```sh
CONDOR_BENCH_PACKS=continuous-stress cargo bench --bench baseline -- \
  --sample-size 25 --warm-up-time 0.3 --measurement-time 1.0
cargo run --example capture_benchmark_report -- continuous-stress visibility-graph
cargo run --example capture_benchmark_report -- continuous-stress topological-fracture-search
cargo run --example compare_benchmark_reports -- \
  artifacts/benchmark-reports/visibility-graph-polygon-scene-stress-pack-v0-alpha.json \
  artifacts/benchmark-reports/topological-fracture-search-polygon-scene-stress-pack-v0-alpha.json \
  artifacts/benchmark-reports/visibility-graph-vs-topological-fracture-search-polygon-scene-stress-pack-v0-alpha.md
```

`CONDOR_BENCH_PACKS` accepts a comma list: `continuous-stress`, `any-angle`,
`story-grid`, `story-weighted`, `uniform`, `weighted`, `atlas`, `community`,
`continuous`, `navmesh` (or `all`).

## Standing summary (wall-clock, lab pack)

- Path costs match between VG and TFS on exact scenes.
- VG wins most families on latency; TFS wins **pillar-forest**.
- Default portfolio pick remains VisibilityGraph.

## SPM stress capture

`repeated-query-static` (4 goals, shared source) is captured for
ContinuousShortestPathMap preprocess-once multi-goal evidence:

```sh
cargo run --example capture_continuous_shortest_path_map_report -- stress
```

Artifact:
`artifacts/benchmark-reports/continuous-shortest-path-map-polygon-scene-stress-pack-v0-alpha.json`
