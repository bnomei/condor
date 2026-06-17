# Tasks

Meta:
- Spec: `weighted-astar-post-goal-regrowth-composition-diagnostics-v0`
- Depends on:
  - `weighted-astar-v0`
  - `weighted-benchmark-pack-expansion-v0`
  - `weighted-astar-post-goal-regrowth-diagnostics-v0`
- Global scope:
  - `src/algorithms/astar.rs`
  - `tests/`
  - `examples/`
  - `loops/pathfinding-algorithm-bakeoff/`
- Outcome:
  - implemented and validated; `C056` then used the captured composition
    evidence to keep weighted work in selection mode and demote stale-entry
    work beneath first-touch sub-incumbent regrowth work

## In Progress

- (none)

## Blocked

- (none)

## Todo

- (none)

## Done

- [x] T001 Extend `AStarDiagnostics` with first-touch versus improvement
  composition counters for accepted post-goal relaxations.
  - Owner: `mayor`
  - Started: `2026-03-12T18:06:12Z`
  - Completed: `2026-03-12T18:10:31Z`
  - Scope: `src/algorithms/astar.rs`
  - Depends on: (none)
  - Covers: `R001`, `R005`
  - Verification_mode: `mayor`
  - DoD:
    - accepted post-goal relaxations are classified as first-touch or
      improvement churn
    - the classification does not change search behavior
  - Validation:
    - `cargo test`
  - Reuse_targets:
    - `src/algorithms/astar.rs`
  - Escalate_if:
    - the packet needs frontier-ordering or pruning changes

- [x] T002 Expose post-goal regrowth composition through the weighted inspector
  and weighted-pack assertions for warehouse, comb, and ridge.
  - Owner: `mayor`
  - Started: `2026-03-12T18:10:31Z`
  - Completed: `2026-03-12T18:17:02Z`
  - Scope: `examples/`, `tests/`
  - Depends on: `T001`
  - Covers: `R002`, `R003`, `R004`, `R005`
  - Verification_mode: `mayor`
  - DoD:
    - the inspector renders post-goal first-touch versus improvement shares
    - weighted-pack assertions prove warehouse has non-trivial composition
      while comb and ridge stay near-zero controls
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
