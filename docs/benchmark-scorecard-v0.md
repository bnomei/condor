# Benchmark Scorecard v0

This scorecard lays out which curated Condor surfaces currently have benchmark
or capture artifacts and where gaps would be listed when present. The goal is
transparency, not a new performance ranking or benchmark driver.

## Scorecard highlights

| Surface | Status | Artifact / Capture | Gap note |
| --- | --- | --- | --- |
| Static grid search (AStar/BFS) | covered | `artifacts/benchmark-reports/astar-scenario-pack-v0-alpha.json` | |
| Story grid lab pack (AStar multi-query families) | capture-only | `artifacts/benchmark-reports/astar-story-grid-lab-pack-v0-alpha.json` / `seed_story_lab_reports` | timings synthetic until Criterion |
| Story weighted lab pack (Dijkstra multi-query) | capture-only | `artifacts/benchmark-reports/dijkstra-story-weighted-lab-pack-v0-alpha.json` / `seed_story_lab_reports` | timings synthetic until Criterion |
| Weighted grid search (Dijkstra) | covered | `artifacts/benchmark-reports/dijkstra-weighted-benchmark-pack-v0-alpha.json` | |
| Community-derived grid stress pack (AStar) | covered | `artifacts/benchmark-reports/astar-community-benchmark-derived-scenario-pack-v0-alpha.json` | |
| Any-angle grid paths (Anya) | capture-only | `artifacts/benchmark-reports/anya-any-angle-benchmark-pack-v0-alpha.json` / `seed_any_angle_lab_reports` | full-pack scenario count matches fixture; timings synthetic until Criterion |
| Exact polygonal scenes (VisibilityGraph) | covered | `artifacts/benchmark-reports/visibility-graph-polygon-scene-pack-v0-alpha.json` | |
| Continuous stress pack (VisibilityGraph) | covered | `artifacts/benchmark-reports/visibility-graph-polygon-scene-stress-pack-v0-alpha.json` | wall-clock Criterion |
| Continuous stress pack (TopologicalFractureSearch) | covered | `artifacts/benchmark-reports/topological-fracture-search-polygon-scene-stress-pack-v0-alpha.json` | wall-clock Criterion; family portfolio vs VG |
| Repeated polygonal queries (ContinuousShortestPathMap) | capture-only | `artifacts/benchmark-reports/continuous-shortest-path-map-polygon-scene-pack-v0-alpha.json` / capture target `capture_continuous_shortest_path_map_report` | |
| Exact navmesh routing (TRAStarBuilder/TA*) | covered | `artifacts/benchmark-reports/ta-star-navmesh-benchmark-pack-v0-alpha.json` | |
| Dynamic navmesh availability foundation | capture-only | capture target `capture_dynamic_navmesh_report` | |
| Dynamic grid replanning (D* Lite) | capture-only | capture target `d-star-lite` | |
| Interpolated dynamic replanning (FieldDStar) | capture-only | capture target `field-d-star` | |
| Prepared static grid baseline (StaticPreparedGrid) | capture-only | `artifacts/benchmark-reports/static-prepared-grid-foundation-v0.json` / capture target `capture_preprocessed_grid_report` | |
| Prepared grid HPA* consumer (HPAStarBuilder) | capture-only | `artifacts/benchmark-reports/static-prepared-grid-foundation-v0.json` / capture target `capture_preprocessed_grid_report` | |
| MAPF foundation and starter baseline | capture-only | capture target `capture_mapf_report` | |
| Solver portfolio catalog | covered | `artifacts/solver-portfolios/solver-portfolio-catalog-v0.json` | |
| Interpolated replanning capture catalog | covered | `artifacts/replanning/interpolated-replanning-capture-catalog-v0.json` | |

## Targeted bench night (authority promotion)

Use pack filters so full baseline is not required:

```sh
# Continuous stress (covered as of 2026-07 wall-clock capture)
CONDOR_BENCH_PACKS=continuous-stress cargo bench --bench baseline -- \
  --sample-size 25 --warm-up-time 0.3 --measurement-time 1.0
cargo run --example capture_benchmark_report -- continuous-stress visibility-graph
cargo run --example capture_benchmark_report -- continuous-stress topological-fracture-search

# Still capture-only until wall-clock recapture:
# CONDOR_BENCH_PACKS=any-angle cargo bench --bench baseline -- ...
# CONDOR_BENCH_PACKS=story-grid cargo bench --bench baseline -- ...
# CONDOR_BENCH_PACKS=story-weighted cargo bench --bench baseline -- ...
```

## Exporting the scorecard

```
cargo run --example capture_benchmark_scorecard
```

This example writes the same table to
`artifacts/catalogs/benchmark-scorecard-v0.json` so tooling, docs, and other
projects can consume the coverage baseline directly.

## Interpretation

- `covered` rows share a canonical artifact that backs the claim for that
  surface.
- The community-derived row is still a Condor-owned internal-improvement pack.
  It is public here because the benchmark artifact and command surface are now
  stable, not because Condor claims official upstream benchmark parity.
- `capture-only` rows rely on trace/capture artifact packs or capture-only
  examples (for example, ContinuousShortestPathMap, D* Lite, FieldDStar,
  dynamic navmesh, prepared-grid, and MAPF) rather than a dedicated benchmark
  scenario pack.
- `gap` rows, when present, explicitly call out missing artifacts so the public
  story does not pretend the repo already solves a measure of coverage for that
  surface.

Link this scorecard from the README and from the release/stability packets so
external adopters immediately see where Condor already publishes proof and
where follow-on work is still pending.
