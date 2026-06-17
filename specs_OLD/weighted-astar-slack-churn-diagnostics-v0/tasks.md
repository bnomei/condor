# Tasks

Meta:
- Spec: `weighted-astar-slack-churn-diagnostics-v0`
- Depends on:
  - `weighted-astar-v0`
  - `weighted-benchmark-pack-expansion-v0`
- Global scope:
  - `src/algorithms/astar.rs`
  - `tests/`
  - `examples/`
  - `loops/pathfinding-algorithm-bakeoff/`
- Outcome:
  - implemented and validated after the phase-aware diagnostics proved that the
    warehouse weighted loss is dominated by post-goal-discovery work and
    stale-pop churn while comb and ridge remain effectively single-phase
    controls

## In Progress

- (none)

## Blocked

- (none)

## Todo

- (none)

## Done

- [x] T002 Extend weighted tests and the weighted inspector so the new
  diagnostics are visible on warehouse, comb, and ridge slices while weighted
  path-cost parity stays intact.
  - Owner: `mayor`
  - Started: `2026-03-12T15:39:58Z`
  - Completed: `2026-03-12T15:42:50Z`
  - Scope: `tests/`, `examples/`
  - Depends on: `T001`
  - Covers: `R002`, `R003`, `R004`
  - Verification_mode: `mayor`
  - DoD:
    - weighted-pack assertions cover the new diagnostics on warehouse, comb,
      and ridge
    - `examples/inspect_weighted_astar.rs` renders the new fields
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

- [x] T001 Extend `AStarInspection` with phase-aware stale-pop and
  heuristic-slack diagnostics for weighted searches without changing the search
  policy.
  - Owner: `mayor`
  - Started: `2026-03-12T15:36:33Z`
  - Completed: `2026-03-12T15:39:58Z`
  - Scope: `src/algorithms/astar.rs`
  - Depends on: (none)
  - Covers: `R001`, `R002`, `R005`
  - Verification_mode: `mayor`
  - DoD:
    - diagnostics distinguish work before first goal discovery from work after
      first goal discovery
    - weighted inspection can expose stale-pop and heuristic-slack phase
      counters without changing search results
    - no frontier-ordering or policy change is introduced
  - Validation:
    - `cargo test`
  - Reuse_targets:
    - `src/algorithms/astar.rs`
  - Escalate_if:
    - the packet requires widening `SearchResult`
    - the phase split cannot be derived from current local search state
