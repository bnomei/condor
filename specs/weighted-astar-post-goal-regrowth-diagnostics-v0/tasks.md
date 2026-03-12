# Tasks

Meta:
- Spec: `weighted-astar-post-goal-regrowth-diagnostics-v0`
- Depends on:
  - `weighted-astar-v0`
  - `weighted-benchmark-pack-expansion-v0`
  - `weighted-astar-post-goal-ordering-diagnostics-v0`
- Global scope:
  - `src/algorithms/astar.rs`
  - `tests/`
  - `examples/`
  - `loops/pathfinding-algorithm-bakeoff/`
- Outcome:
  - implemented and validated; `C054` then used the captured regrowth evidence
    to keep weighted work in selection mode and demote comparator-style
    branches beneath sub-incumbent regrowth-focused work

## In Progress

- (none)

## Blocked

- (none)

## Todo

- (none)

## Done

- [x] T001 Extend `AStarDiagnostics` with post-goal relaxation-attempt and
  accepted-relaxation counters that engage only after first goal discovery.
  - Owner: `mayor`
  - Started: `2026-03-12T17:37:31Z`
  - Completed: `2026-03-12T17:41:16Z`
  - Scope: `src/algorithms/astar.rs`
  - Depends on: (none)
  - Covers: `R001`, `R005`
  - Verification_mode: `mayor`
  - DoD:
    - post-goal relaxation attempts are counted without changing search
      behavior
    - accepted relaxations after first goal discovery are counted without
      widening the public search result type
  - Validation:
    - `cargo test`
  - Reuse_targets:
    - `src/algorithms/astar.rs`
  - Escalate_if:
    - the packet needs frontier-ordering or pruning changes

- [x] T002 Expose post-goal regrowth metrics through the weighted inspector and
  weighted-pack assertions for warehouse, comb, and ridge.
  - Owner: `mayor`
  - Started: `2026-03-12T17:41:16Z`
  - Completed: `2026-03-12T17:45:49Z`
  - Scope: `examples/`, `tests/`
  - Depends on: `T001`
  - Covers: `R002`, `R003`, `R004`, `R005`
  - Verification_mode: `mayor`
  - DoD:
    - the inspector renders post-goal regrowth metrics with phase-local
      denominators
    - weighted-pack assertions prove warehouse has non-trivial post-goal
      regrowth while comb and ridge stay near-zero controls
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
    - the packet needs manifest or report-schema changes
