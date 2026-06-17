# Design -- algorithm-comparison-benchmark-v0

## Summary

Generalize the current single-algorithm benchmark/report path into a
multi-algorithm flow for `Bfs` and `AStar` while keeping the current scenario
pack, report schema, and correctness assumptions fixed.

This spec stays inside the benchmark tooling surfaces:

- `benches/`
- `examples/`
- `artifacts/benchmark-reports/`

It should not widen the library API or change the scenario pack definition.

## Discovery Findings

- `benches/baseline.rs` is still single-algorithm even though `AStar` now
  exists and is validated.
- `benches/scenario_pack.rs` currently bakes the algorithm name into
  `benchmark_id`, which prevents reuse across multiple algorithms.
- `examples/capture_benchmark_report.rs` is already schema-stable, but it is
  hardcoded to BFS.
- The current canonical BFS artifact already proves the JSON report flow is
  working, so the smallest clean extension is parameterization, not a new
  schema.

## Proposed Shape

- Refactor benchmark scenario support so each scenario can derive a benchmark id
  from an algorithm name instead of hardcoding `bfs/...`.
- Update `benches/baseline.rs` to benchmark both `Bfs` and `AStar`.
- Update `examples/capture_benchmark_report.rs` to:
  - accept an algorithm selector
  - capture search stats for the selected algorithm
  - load the matching Criterion estimate files
  - default the output path to `artifacts/benchmark-reports/<algorithm>-scenario-pack-v0-alpha.json`
- Track the first canonical A* artifact under
  `artifacts/benchmark-reports/astar-scenario-pack-v0-alpha.json`.

## Verification Plan

- `cargo test`
- `cargo check --benches`
- `cargo bench --bench baseline`
- `cargo run --example capture_benchmark_report -- bfs artifacts/benchmark-reports/bfs-scenario-pack-v0-alpha.json`
- `cargo run --example capture_benchmark_report -- astar artifacts/benchmark-reports/astar-scenario-pack-v0-alpha.json`
- `cargo fmt --all`
- `cargo clippy --all-targets --all-features -- -D warnings`
