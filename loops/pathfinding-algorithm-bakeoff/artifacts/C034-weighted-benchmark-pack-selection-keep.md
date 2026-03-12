# C034 Weighted Benchmark Pack Selection -- Keep

Date: 2026-03-12
Loop: `pathfinding-algorithm-bakeoff`
Cycle: `C034`
Recommendation: `keep`

## Question

What is the first bounded packet that should follow
`weighted-grid-and-dijkstra-v0` to make the weighted problem model comparable?

## Branches reviewed

1. Weighted correctness/corpus fixture expansion
2. Weighted benchmark-pack expansion
3. Weighted `AStar` support

## Repo-local evidence

- `tests/weighted_cost_fixture_pack_v0.rs` proves only weighted toy
  correctness today.
- `fixtures/benchmark_scenario_pack_v0.toml` remains entirely `cost_model =
  "uniform"`.
- `benches/scenario_pack.rs` rejects any benchmark scenario whose `cost_model`
  is not `"uniform"`.
- `benches/baseline.rs` benchmarks only the current uniform portfolio.
- `examples/capture_benchmark_report.rs` still exposes only the uniform-pack
  algorithms and does not support `Dijkstra`.

## Decision

Keep the weighted benchmark-pack branch and emit
`weighted-benchmark-pack-v0`.

Why this branch wins:

- highest evaluator readiness: the weighted core contract already exists
- highest portfolio leverage: it turns weighted work into something the harness
  can compare instead of leaving `Dijkstra` trapped in toy fixtures
- bounded scope: manifest, loader, benchmark selection, and report capture can
  land without forcing weighted `AStar` in the same packet

Why the others were deferred:

- Weighted correctness/corpus expansion alone is too narrow because weighted
  toy correctness already exists and would still leave no canonical weighted
  benchmark lane.
- Weighted `AStar` support is premature because the repo does not yet have a
  frozen weighted benchmark pack to compare it against.

## Emitted spec

- `specs/weighted-benchmark-pack-v0/`

## Next move

Implement `weighted-benchmark-pack-v0`, then reopen the bakeoff loop once the
weighted benchmark lane has a canonical `Dijkstra` baseline artifact.
