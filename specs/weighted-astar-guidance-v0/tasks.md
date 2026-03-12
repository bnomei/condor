# Tasks

Meta:
- Spec: `weighted-astar-guidance-v0`
- Depends on:
  - `weighted-astar-v0`
  - `weighted-benchmark-pack-expansion-v0`
- Global scope:
  - `src/algorithms/astar.rs`
  - `tests/`
  - `examples/`
  - `artifacts/benchmark-reports/`
  - `loops/pathfinding-algorithm-bakeoff/`
- Outcome:
  - implemented and evaluated, then reverted by `pathfinding-algorithm-bakeoff/C041` after the weighted-only gate recovered only one of the two target weighted loss slices and reduced the widened weighted standing from `4/6` wins to `3/6`

## In Progress

- (none)

## Blocked

- (none)

## Todo

- (none)

## Done

- [x] T003 Refresh weighted artifacts and temporary uniform-control evidence so
  the loop can keep or revert the packet without disturbing the canonical
  uniform artifact on failure.
  - Owner: `codex`
  - Started: `2026-03-12T14:17:16Z`
  - Completed: `2026-03-12T14:25:25Z`
  - Scope: `examples/`, `artifacts/benchmark-reports/`, `loops/pathfinding-algorithm-bakeoff/`
  - Depends on: `T001`, `T002`
  - Covers: `R003`, `R004`, `R005`
  - Verification_mode: `mayor`
  - DoD:
    - weighted `AStar` report artifact is refreshed
    - weighted comparison artifact is refreshed
    - temporary uniform-control evidence is captured for loop evaluation
  - Validation:
    - `cargo check --benches`
    - `cargo bench --bench baseline astar/`
    - `cargo run --example capture_benchmark_report -- weighted astar`
    - `cargo run --example compare_benchmark_reports -- artifacts/benchmark-reports/astar-weighted-benchmark-pack-v0-alpha.json artifacts/benchmark-reports/dijkstra-weighted-benchmark-pack-v0-alpha.json artifacts/benchmark-reports/astar-vs-dijkstra-weighted-benchmark-pack-v0-alpha.md`
    - `cargo run --example inspect_weighted_astar -- weighted-warehouse-lanes-24x18`
    - `cargo run --example inspect_weighted_astar -- weighted-comb-trap-20x10`
    - `cargo run --example capture_benchmark_report -- uniform astar /tmp/weighted-astar-guidance-uniform-control.json`
  - Reuse_targets:
    - `examples/capture_benchmark_report.rs`
    - `examples/inspect_weighted_astar.rs`
    - `artifacts/benchmark-reports/astar-weighted-benchmark-pack-v0-alpha.json`
    - `artifacts/benchmark-reports/astar-vs-dijkstra-weighted-benchmark-pack-v0-alpha.md`
  - Escalate_if:
    - the packet requires full-suite benchmark reruns outside `astar/`
- [x] T002 Extend weighted correctness and diagnostic coverage so the packet can
  prove weighted path-cost parity while making the weighted-only behavior
  inspectable.
  - Owner: `codex`
  - Started: `2026-03-12T14:14:16Z`
  - Completed: `2026-03-12T14:17:16Z`
  - Scope: `tests/`, `examples/`
  - Depends on: `T001`
  - Covers: `R001`, `R003`, `R005`
  - Verification_mode: `mayor`
  - DoD:
    - weighted fixtures still prove `AStar` against `Dijkstra`
    - weighted diagnostics remain usable on the current loss slices
    - uniform correctness coverage stays green
  - Validation:
    - `cargo test`
  - Reuse_targets:
    - `tests/weighted_cost_fixture_pack_v0.rs`
    - `examples/inspect_weighted_astar.rs`
  - Escalate_if:
    - the packet needs new benchmark generators or manifest changes
- [x] T001 Implement a weighted-only frontier-guidance path in `AStar` that
  keeps the current uniform comparator unchanged while enabling the selected
  weighted guidance candidate.
  - Owner: `codex`
  - Started: `2026-03-12T14:10:00Z`
  - Completed: `2026-03-12T14:14:16Z`
  - Scope: `src/algorithms/astar.rs`, `src/grid.rs`
  - Depends on: (none)
  - Covers: `R001`, `R002`, `R005`
  - Verification_mode: `mayor`
  - Validation:
    - `cargo test`
