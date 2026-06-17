# Tasks

## Ready

- (none)

## In Progress

- (none)

## Done

- [x] T003 Extend the weighted benchmark lane to measure and capture `AStar`
  on the frozen weighted pack, then seed the canonical weighted `AStar`
  artifact.
  - Owner: `codex`
  - Started: `2026-03-12T13:05:16Z`
  - Completed: `2026-03-12T13:13:50Z`
  - Scope: `benches/`, `examples/`, `artifacts/benchmark-reports/`
  - Validation:
    - `cargo check --benches`
    - `cargo bench --bench baseline`
    - `cargo run --example capture_benchmark_report -- weighted dijkstra`
    - `cargo run --example capture_benchmark_report -- weighted astar`
    - `cargo run --example compare_benchmark_reports -- artifacts/benchmark-reports/astar-weighted-benchmark-pack-v0-alpha.json artifacts/benchmark-reports/dijkstra-weighted-benchmark-pack-v0-alpha.json artifacts/benchmark-reports/astar-vs-dijkstra-weighted-benchmark-pack-v0-alpha.md`
- [x] T002 Extend weighted executable fixtures and capture-path tests so
  `AStar` is proven on the current weighted toy cases and accepted by the
  weighted capture selector.
  - Owner: `codex`
  - Started: `2026-03-12T13:04:00Z`
  - Completed: `2026-03-12T13:05:16Z`
  - Scope: `tests/`, `examples/`
  - Validation:
    - `cargo test`
- [x] T001 Generalize `AStar` to weighted traversal costs while preserving the
  current uniform-cost behavior and weighted inspection correctness.
  - Owner: `codex`
  - Started: `2026-03-12T13:01:54Z`
  - Completed: `2026-03-12T13:04:00Z`
  - Scope: `src/`
  - Validation:
    - `cargo test`
