# Tasks

Meta:
- Spec: `weighted-astar-goal-bound-pruning-v0`
- Depends on:
  - `weighted-astar-v0`
  - `weighted-benchmark-pack-expansion-v0`
  - `weighted-astar-slack-churn-diagnostics-v0`
- Global scope:
  - `src/algorithms/astar.rs`
  - `tests/`
  - `examples/`
  - `artifacts/benchmark-reports/`
  - `loops/pathfinding-algorithm-bakeoff/`
- Outcome:
  - implemented and evaluated, then reverted by `pathfinding-algorithm-bakeoff/C046`
    after the incumbent-bound path reduced weighted visited nodes by only one
    node per scenario while regressing runtime on every weighted slice and
    leaving the weighted standing unchanged at `4/6`

## In Progress

- (none)

## Blocked

- (none)

## Todo

- (none)

## Done

- [x] T001 Implement a weighted-only incumbent goal-cost bound in `AStar` that
  can prune provably non-improving post-goal work without changing the current
  uniform path.
  - Owner: `mayor`
  - Started: `2026-03-12T15:55:09Z`
  - Completed: `2026-03-12T15:58:37Z`
  - Scope: `src/algorithms/astar.rs`
  - Depends on: (none)
  - Covers: `R001`, `R002`, `R005`
  - Verification_mode: `mayor`
  - DoD:
    - weighted searches can retain the first discovered goal cost as an
      incumbent bound
    - pruning decisions stay local to weighted mode and preserve correctness
      against the current weighted contract
    - uniform searches keep the current behavior
  - Validation:
    - `cargo test`
  - Reuse_targets:
    - `src/algorithms/astar.rs`
  - Escalate_if:
    - correctness depends on widening the public API
    - the bound cannot be justified from local search state
- [x] T002 Extend weighted tests and the weighted inspector so incumbent-bound
  engagement is visible on warehouse, comb, and ridge while weighted path-cost
  parity stays intact.
  - Owner: `mayor`
  - Started: `2026-03-12T15:58:37Z`
  - Completed: `2026-03-12T15:59:33Z`
  - Scope: `tests/`, `examples/`
  - Depends on: `T001`
  - Covers: `R002`, `R003`, `R004`
  - Verification_mode: `mayor`
  - DoD:
    - weighted-pack assertions cover bound engagement on warehouse and control
      behavior on comb and ridge
    - `examples/inspect_weighted_astar.rs` renders the new bound-related fields
    - weighted path-cost parity against `Dijkstra` stays green
  - Validation:
    - `cargo test`
    - `cargo run --example inspect_weighted_astar -- weighted-warehouse-lanes-24x18`
    - `cargo run --example inspect_weighted_astar -- weighted-comb-trap-20x10`
    - `cargo run --example inspect_weighted_astar -- weighted-ridge-bands-24x24`
  - Reuse_targets:
    - `tests/weighted_benchmark_scenario_pack_v0.rs`
    - `examples/inspect_weighted_astar.rs`
  - Escalate_if:
    - the packet needs benchmark-manifest changes
- [x] T003 Refresh weighted candidate artifacts and temporary uniform-control
  evidence so the loop can keep or revert the incumbent-bound packet without
  disturbing the canonical weighted baseline on failure.
  - Owner: `mayor`
  - Started: `2026-03-12T15:59:33Z`
  - Completed: `2026-03-12T16:04:58Z`
  - Scope: `examples/`, `artifacts/benchmark-reports/`, `loops/pathfinding-algorithm-bakeoff/`
  - Depends on: `T001`, `T002`
  - Covers: `R003`, `R004`, `R005`
  - Verification_mode: `mayor`
  - DoD:
    - weighted candidate `AStar` report artifact is refreshed
    - weighted candidate comparison artifact is refreshed
    - temporary uniform-control evidence is captured
    - warehouse, comb, and ridge diagnostics are captured for the keep-or-revert cycle
  - Validation:
    - `cargo check --benches`
    - `cargo bench --bench baseline astar/`
    - `cargo run --example capture_benchmark_report -- weighted astar loops/pathfinding-algorithm-bakeoff/artifacts/C046-astar-weighted-benchmark-pack-v0-candidate.json`
    - `cargo run --example compare_benchmark_reports -- loops/pathfinding-algorithm-bakeoff/artifacts/C046-astar-weighted-benchmark-pack-v0-candidate.json artifacts/benchmark-reports/dijkstra-weighted-benchmark-pack-v0-alpha.json loops/pathfinding-algorithm-bakeoff/artifacts/C046-astar-vs-dijkstra-weighted-benchmark-pack-v0-candidate.md`
    - `cargo run --example capture_benchmark_report -- uniform astar loops/pathfinding-algorithm-bakeoff/artifacts/C046-astar-uniform-control.json`
    - `jq -c '.scenarios[] | [.scenario_id, .path_cost, .visited_nodes]' loops/pathfinding-algorithm-bakeoff/artifacts/C046-astar-uniform-control.json artifacts/benchmark-reports/astar-scenario-pack-v0-alpha.json`
    - `cargo run --example inspect_weighted_astar -- weighted-warehouse-lanes-24x18 loops/pathfinding-algorithm-bakeoff/artifacts/C046-weighted-warehouse-lanes-24x18-diagnostics.md`
    - `cargo run --example inspect_weighted_astar -- weighted-comb-trap-20x10 loops/pathfinding-algorithm-bakeoff/artifacts/C046-weighted-comb-trap-20x10-diagnostics.md`
    - `cargo run --example inspect_weighted_astar -- weighted-ridge-bands-24x24 loops/pathfinding-algorithm-bakeoff/artifacts/C046-weighted-ridge-bands-24x24-diagnostics.md`
  - Reuse_targets:
    - `examples/capture_benchmark_report.rs`
    - `examples/inspect_weighted_astar.rs`
    - `artifacts/benchmark-reports/astar-weighted-benchmark-pack-v0-alpha.json`
    - `artifacts/benchmark-reports/astar-vs-dijkstra-weighted-benchmark-pack-v0-alpha.md`
  - Escalate_if:
    - the packet requires full-suite benchmark reruns outside `astar/`
