# Tasks -- dynamic-replanning-foundation-v0

Meta:
- Spec: dynamic-replanning-foundation-v0 -- stateful grid replanning contract
  plus first `LifelongPlanningAStar` packet
- Depends on: `benchmark-atlas-foundation-v0`
- Global scope:
  - `artifacts/benchmark-reports/`
  - `docs/`
  - `examples/`
  - `fixtures/`
  - `src/`
  - `tests/`

## In Progress

- (none)

## Blocked

- (none)

## Todo

- (none)

## Done

- [x] T003: add replanning trace capture/report surfaces and starter canonical
  artifacts so cold-start versus repair costs become first-class comparable
  evidence (owner: mayor) (scope: `artifacts/benchmark-reports/`, `docs/`,
  `examples/`, `tests/`) (depends: T001, T002)
  - Started: `2026-03-15T11:55:42Z`
  - Completed: `2026-03-15T11:55:42Z`
  - Covers: R003, R004, R006
  - Verification_mode: mayor
  - DoD:
    - trace capture distinguishes cold-start and repair timings
    - starter canonical artifacts exist for at least one deterministic update
      trace pack
    - docs state that `DStarLite` and `FieldDStar` remain follow-on packets
  - Validation:
    - `cargo test`
    - `cargo fmt --all`
    - `cargo clippy --all-targets --all-features -- -D warnings`
  - Reuse_targets:
    - `examples/capture_benchmark_report.rs`
    - `examples/support/benchmark_report_support.rs`
    - `docs/benchmark-harness-v0.md`
  - Escalate_if:
    - trace reporting should be split into a separate benchmark-harness packet
      before replanning implementation continues

- [x] T002: implement `LifelongPlanningAStar` as the first incremental grid
  algorithm on the new contract while preserving exact path-cost semantics on
  the current integer grid model (owner: mayor) (scope: `src/`) (depends:
  T001)
  - Started: `2026-03-15T11:55:42Z`
  - Completed: `2026-03-15T11:55:42Z`
  - Covers: R002, R005, R006
  - Verification_mode: mayor
  - DoD:
    - `LifelongPlanningAStar` reuses prior search state across declared updates
    - exact path-cost semantics remain intact on the current grid model
    - the packet does not implement `DStarLite` or `FieldDStar`
  - Validation:
    - `cargo test`
  - Reuse_targets:
    - `src/algorithms/astar.rs`
    - `src/algorithms/dijkstra.rs`
  - Escalate_if:
    - the current integer grid model cannot express the first honest replanning
      packet without a prior movement-model split

- [x] T001: add a stateful replanning contract plus deterministic update-trace
  fixture/loader surfaces so incremental search no longer has to masquerade as
  a one-shot `Pathfinder` call (owner: mayor) (scope: `fixtures/`, `src/`,
  `tests/`) (depends: -)
  - Started: `2026-03-15T11:55:42Z`
  - Completed: `2026-03-15T11:55:42Z`
  - Covers: R001, R003, R005
  - Verification_mode: mayor
  - DoD:
    - a stateful replanning contract exists for grid update traces
    - update-trace fixtures can express initial query, later updates, and
      expected outcomes
    - the current one-shot `Pathfinder` trait remains unchanged
  - Validation:
    - `cargo test`
  - Reuse_targets:
    - `src/search.rs`
    - `src/shortest_path_map.rs`
    - `tests/continuous_shortest_path_map_v0.rs`
  - Escalate_if:
    - the smallest honest trace contract still requires redesign of the
      repo-wide report schema before any replanning code can land
