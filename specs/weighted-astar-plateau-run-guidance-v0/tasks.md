# Tasks

Meta:
- Spec: `weighted-astar-plateau-run-guidance-v0`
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
  - implemented and evaluated, then reverted by `pathfinding-algorithm-bakeoff/C043` after the goal-cost plateau gate preserved uniform control but left both target weighted loss slices unresolved and regressed every weighted scenario versus the restored baseline

## In Progress

- (none)

## Blocked

- (none)

## Todo

- (none)

## Done

- [x] T001 Implement a plateau-run-gated equal-`f` guidance path in `AStar`
  that stays off by default and only activates on weighted low-churn plateau
  signatures.
  - Owner: `mayor`
  - Started: `2026-03-12T14:41:11Z`
  - Completed: `2026-03-12T15:18:01Z`
  - Scope:
    - `src/algorithms/astar.rs`
    - `src/grid.rs`
  - Depends on: (none)
  - Covers: `R001`, `R002`, `R005`
  - Verification_mode: `mayor`
  - DoD:
    - weighted searches keep the current comparator path until the plateau-run
      trigger trips
    - the plateau-run trigger is derived from sustained same-`f` behavior and
      low stale-pop pressure on the live goal-cost plateau inside the current
      search
    - uniform searches keep the current frontier ordering path
  - Validation:
    - `cargo test`
  - Reuse_targets:
    - `src/algorithms/astar.rs`
    - `src/grid.rs`
  - Escalate_if:
    - the trigger cannot be derived from current local search state
    - the implementation needs a public API change

- [x] T002 Extend weighted correctness and diagnostic coverage so the packet can
  prove path-cost parity and show where plateau-run guidance activates.
  - Owner: `mayor`
  - Started: `2026-03-12T14:41:11Z`
  - Completed: `2026-03-12T15:18:01Z`
  - Scope: `tests/`, `examples/`
  - Depends on: `T001`
  - Covers: `R001`, `R003`, `R005`
  - Verification_mode: `mayor`
  - DoD:
    - weighted fixtures still prove `AStar` against `Dijkstra`
    - weighted diagnostics make plateau-run activation inspectable on the comb,
      warehouse, and ridge control slices
    - uniform correctness coverage stays green
  - Validation:
    - `cargo test`
  - Reuse_targets:
    - `tests/weighted_cost_fixture_pack_v0.rs`
    - `examples/inspect_weighted_astar.rs`
  - Escalate_if:
    - the packet needs new benchmark generators or manifest changes

- [x] T003 Refresh weighted artifacts and temporary uniform-control evidence so
  the loop can keep or revert the plateau-run packet without disturbing the
  canonical uniform artifact on failure.
  - Owner: `mayor`
  - Started: `2026-03-12T15:18:01Z`
  - Completed: `2026-03-12T15:27:29Z`
  - Scope:
    - `examples/`
    - `artifacts/benchmark-reports/`
    - `loops/pathfinding-algorithm-bakeoff/`
  - Depends on: `T001`, `T002`
  - Covers: `R003`, `R004`, `R005`
  - Verification_mode: `mayor`
  - DoD:
    - weighted `AStar` report artifact is refreshed
    - weighted comparison artifact is refreshed
    - temporary uniform-control evidence is captured
    - comb, warehouse, and ridge diagnostics are captured for the keep/revert
      cycle
  - Validation:
    - `cargo check --benches`
    - `cargo bench --bench baseline astar/`
    - `cargo run --example capture_benchmark_report -- weighted astar`
    - `cargo run --example compare_benchmark_reports -- artifacts/benchmark-reports/astar-weighted-benchmark-pack-v0-alpha.json artifacts/benchmark-reports/dijkstra-weighted-benchmark-pack-v0-alpha.json artifacts/benchmark-reports/astar-vs-dijkstra-weighted-benchmark-pack-v0-alpha.md`
    - `cargo run --example inspect_weighted_astar -- weighted-warehouse-lanes-24x18`
    - `cargo run --example inspect_weighted_astar -- weighted-comb-trap-20x10`
    - `cargo run --example inspect_weighted_astar -- weighted-ridge-bands-24x24`
    - `cargo run --example capture_benchmark_report -- uniform astar /tmp/weighted-astar-plateau-run-uniform-control.json`
  - Reuse_targets:
    - `examples/capture_benchmark_report.rs`
    - `examples/inspect_weighted_astar.rs`
    - `artifacts/benchmark-reports/astar-weighted-benchmark-pack-v0-alpha.json`
    - `artifacts/benchmark-reports/astar-vs-dijkstra-weighted-benchmark-pack-v0-alpha.md`
  - Escalate_if:
    - the packet requires full-suite benchmark reruns outside `astar/`
