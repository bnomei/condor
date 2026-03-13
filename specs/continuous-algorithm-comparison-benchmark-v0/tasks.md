# Tasks -- continuous-algorithm-comparison-benchmark-v0

Meta:
- Spec: continuous-algorithm-comparison-benchmark-v0 -- first benchmark/report
  wave for the exact continuous polygon-scene lane
- Depends on: `visibility-graph-v0`, `topological-fracture-search-v0`
- Global scope:
  - `benches/`
  - `examples/`
  - `src/`
  - `artifacts/benchmark-reports/`

## In Progress

- (none)

## Blocked

- (none)

## Todo

- (none)

## Done

- [x] T001: add bounded continuous benchmark selection and report-capture
  support for the polygon-scene pack without regressing the existing grid
  benchmark entry points (owner: mayor) (scope: `src/`, `examples/`)
  (depends: -)
  - Started: `2026-03-13T08:08:00Z`
  - Completed: `2026-03-13T08:13:40Z`
  - Covers: R001, R002, R004
  - Verification_mode: mayor
  - DoD:
    - the repo can select the polygon-scene pack and a continuous algorithm
      for capture
    - continuous captures report duration, path cost, and visited nodes
    - the existing grid capture path remains intact
  - Validation:
    - `cargo check --benches --examples`
    - `cargo test`
  - Reuse_targets:
    - `src/benchmark_capture.rs`
    - `examples/capture_benchmark_report.rs`
    - `examples/support/benchmark_report_support.rs`
  - Escalate_if:
    - the current report schema cannot represent continuous pack results
      honestly without a broader schema change

- [x] T002: add the first continuous benchmark wave for `VisibilityGraph` and
  `TopologicalFractureSearch` on the polygon-scene pack and capture canonical
  report artifacts for both algorithms (owner: mayor) (scope:
  `benches/`, `artifacts/benchmark-reports/`) (depends: T001)
  - Started: `2026-03-13T08:13:40Z`
  - Completed: `2026-03-13T08:18:12Z`
  - Covers: R001, R002, R005
  - Verification_mode: mayor
  - DoD:
    - the repo benchmarks both exact continuous algorithms on the polygon pack
    - each algorithm has one canonical continuous report artifact
    - the packet does not widen the polygon pack or introduce a third
      continuous family
  - Validation:
    - `cargo check --benches --examples`
    - `cargo test`
  - Reuse_targets:
    - `benches/baseline.rs`
    - `fixtures/polygon_scene_pack_v0.toml`
  - Escalate_if:
    - the current polygon-scene pack is too small or too noisy to benchmark
      honestly without a new harness packet first

- [x] T003: generate the first canonical pairwise comparison artifact for
  `VisibilityGraph` versus `TopologicalFractureSearch` on the polygon-scene
  pack (owner: mayor) (scope: `examples/`, `artifacts/benchmark-reports/`)
  (depends: T002)
  - Started: `2026-03-13T08:18:12Z`
  - Completed: `2026-03-13T08:21:30Z`
  - Covers: R003, R005
  - Verification_mode: mayor
  - DoD:
    - the repo produces a pairwise comparison artifact for the first
      continuous comparison pair
    - the artifact uses the same polygon-scene pack for both algorithms
    - the packet leaves the grid comparison flow intact
  - Validation:
    - `cargo check --benches --examples`
    - `cargo test`
    - `cargo fmt --all`
    - `cargo clippy --all-targets --all-features -- -D warnings`
  - Reuse_targets:
    - `examples/compare_benchmark_reports.rs`
    - `artifacts/benchmark-reports/astar-vs-dijkstra-weighted-benchmark-pack-v0-alpha.md`
  - Escalate_if:
    - the comparison surface needs a broader portfolio/harness redesign first
