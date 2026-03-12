# Tasks

Meta:
- Spec: `weighted-astar-post-goal-ordering-diagnostics-v0`
- Depends on:
  - `weighted-astar-v0`
  - `weighted-benchmark-pack-expansion-v0`
  - `weighted-astar-slack-churn-diagnostics-v0`
- Global scope:
  - `src/algorithms/astar.rs`
  - `tests/`
  - `examples/`
  - `loops/pathfinding-algorithm-bakeoff/`
- Outcome:
  - implemented and validated; `C053` then used the captured ordering evidence
    to reject a goal-cost plateau explanation for the warehouse tail and emit
    `weighted-astar-post-goal-regrowth-diagnostics-v0`

## In Progress

- (none)

## Blocked

- (none)

## Todo

- (none)

## Done

- [x] T001 Extend `AStarDiagnostics` with first-goal-cost band counters for the
  queued frontier at discovery time and for post-goal visited/stale work.
  - Owner: `mayor`
  - Started: `2026-03-12T17:30:12Z`
  - Completed: `2026-03-12T17:33:58Z`
  - Scope: `src/algorithms/astar.rs`
  - Depends on: (none)
  - Covers: `R001`, `R002`, `R005`
  - Verification_mode: `mayor`
  - DoD:
    - frontier composition at first goal discovery is inspectable below / at /
      above the first discovered goal cost
    - post-goal visited nodes and stale pops are classified by the same goal
      cost bands
    - search behavior remains unchanged
  - Validation:
    - `cargo test`
  - Reuse_targets:
    - `src/algorithms/astar.rs`
  - Escalate_if:
    - the packet needs a frontier-ordering change

- [x] T002 Expose the new goal-cost-band diagnostics through the weighted
  inspector and widened weighted-pack assertions.
  - Owner: `mayor`
  - Started: `2026-03-12T17:33:58Z`
  - Completed: `2026-03-12T17:37:31Z`
  - Scope: `examples/`, `tests/`
  - Depends on: `T001`
  - Covers: `R003`, `R004`, `R005`
  - Verification_mode: `mayor`
  - DoD:
    - `examples/inspect_weighted_astar.rs` renders the new post-goal ordering
      section
    - weighted-pack assertions cover warehouse, comb, and ridge consistency for
      the new counters
    - weighted `AStar` vs `Dijkstra` path-cost parity remains green
  - Validation:
    - `cargo test`
    - `cargo run --example inspect_weighted_astar -- weighted-warehouse-lanes-24x18`
    - `cargo run --example inspect_weighted_astar -- weighted-comb-trap-20x10`
    - `cargo run --example inspect_weighted_astar -- weighted-ridge-bands-24x24`
  - Reuse_targets:
    - `examples/inspect_weighted_astar.rs`
    - `tests/weighted_benchmark_scenario_pack_v0.rs`
  - Escalate_if:
    - the packet needs benchmark-manifest changes
