# Tasks

Meta:
- Spec: `weighted-astar-first-touch-regrowth-slack-diagnostics-v0`
- Depends on:
  - `weighted-astar-v0`
  - `weighted-benchmark-pack-expansion-v0`
  - `weighted-astar-post-goal-regrowth-composition-diagnostics-v0`
- Global scope:
  - `src/algorithms/astar.rs`
  - `tests/`
  - `examples/`
  - `loops/pathfinding-algorithm-bakeoff/`
- Outcome:
  - implemented and validated; `C058` then used the captured slack-band
    evidence to keep weighted work in selection mode and prioritize high-slack
    first-touch warehouse follow-ups over lower-signal repeats

## In Progress

- (none)

## Blocked

- (none)

## Todo

- (none)

## Done

- [x] T001 Extend `AStarDiagnostics` with heuristic-slack-band counters for
  first-touch accepted post-goal relaxations.
  - Owner: `mayor`
  - Started: `2026-03-12T18:22:03Z`
  - Completed: `2026-03-12T18:27:14Z`
  - Scope: `src/algorithms/astar.rs`
  - Depends on: (none)
  - Covers: `R001`, `R005`
  - Verification_mode: `mayor`
  - DoD:
    - first-touch accepted post-goal relaxations are classified by slack band
    - the classification does not change search behavior
  - Validation:
    - `cargo test`
  - Reuse_targets:
    - `src/algorithms/astar.rs`
  - Escalate_if:
    - the packet needs frontier-ordering or pruning changes

- [x] T002 Expose first-touch post-goal slack composition through the weighted
  inspector and weighted-pack assertions for warehouse, comb, and ridge.
  - Owner: `mayor`
  - Started: `2026-03-12T18:27:14Z`
  - Completed: `2026-03-12T18:34:58Z`
  - Scope: `examples/`, `tests/`
  - Depends on: `T001`
  - Covers: `R002`, `R003`, `R004`, `R005`
  - Verification_mode: `mayor`
  - DoD:
    - the inspector renders first-touch post-goal slack counts and shares
    - weighted-pack assertions prove warehouse has non-trivial first-touch
      slack composition while comb and ridge stay near-zero controls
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
