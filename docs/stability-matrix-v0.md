# Stability Matrix v0

The stability matrix catalogs the curated entrypoints and supporting packets by
ready status so adopters can tell at a glance what is stable, what is watch-only,
and what is supporting reference material.

## Classes

- `stable`: surfaces marked `UseNow` by the solver portfolio and backed by
evidence such as benchmark artifacts or tracked catalog exports.
- `watch-only`: expanding lanes (for example, D* Lite and FieldDStar) that stay
on the solver-portfolio radar but are not the settled default yet.
- `supporting`: reference surfaces such as the solver portfolio catalog, consumer
surface index, and interpolated capture catalog that help discovery and
transparency without claiming a primary default.

## Matrix highlights

| Surface | Class | Entry point | Evidence |
| --- | --- | --- | --- |
| Static grid search (AStar/Bfs) | stable | `AStar` | solver-portfolio + astar scenario pack |
| Weighted grid search (Dijkstra) | stable | `Dijkstra` | solver-portfolio + weighted benchmark pack |
| Any-angle grid paths (Anya) | stable | `Anya` | solver-portfolio + Anya pack |
| Exact polygonal scenes (VisibilityGraph) | stable | `VisibilityGraph` | solver-portfolio + visibility pack |
| Exact navmesh routing (TRAStarBuilder) | stable | `TRAStarBuilder` | solver-portfolio + TA* navmesh pack |
| Dynamic navmesh availability foundation | supporting | `DynamicNavmeshState` | dynamic navmesh doc + capture target |
| Dynamic grid replanning (D* Lite) | watch-only | `DStarLite` | solver-portfolio watch status + deterministic capture |
| Interpolated dynamic replanning (FieldDStar) | watch-only | `FieldDStar` | solver-portfolio watch status + deterministic capture |
| Prepared static grid baseline (StaticPreparedGrid) | supporting | `StaticPreparedGrid` | prepared-grid doc + static prepared-grid report |
| Prepared grid HPA* consumer (HPAStarBuilder) | watch-only | `HPAStarBuilder` | prepared-grid doc + static prepared-grid report |
| MAPF foundation and starter baseline | supporting | `condor::mapf` | MAPF doc + capture target |
| Repeated polygonal queries (ContinuousShortestPathMap) | supporting | `ContinuousShortestPathMap` | repeated-query capture artifact + catalog doc |
| Solver portfolio catalog | supporting | `SolverPortfolio::catalog` | catalog artifact |
| Consumer surface index | supporting | `condor_bench::consumer_surface_index::ConsumerSurfaceIndex::catalog` | discovery doc + example |
| Interpolated replanning capture catalog | supporting | `condor_bench::replanning_capture_catalog::InterpolatedReplanningCaptureCatalog::catalog` | capture catalog artifact |
| Benchmark progress tracker | supporting | `condor_bench::benchmark_progress_tracker::BenchmarkProgressTracker::rows` | tracker artifact + capture command |

## Export

```
cargo run -p condor-bench --example capture_stability_matrix
```

That command writes the same table to
`artifacts/catalogs/stability-matrix-v0.json` so automation or docs can consume
the classification directly.

## Interpretation

Pair the stability matrix with the benchmark scorecard so you know both whether
an entrypoint is stable and whether it already publishes benchmark or capture
proof. Watch-only rows stay explicitly noted, and supporting rows point to the
consumer discovery and catalog surfaces that contextualize the evidence.

Use [`docs/lanes/README.md`](docs/lanes/README.md) for lane-level canonical vs
candidate status and [`docs/promotion/README.md`](docs/promotion/README.md) for
shared promotion lifecycle and gate policy.
