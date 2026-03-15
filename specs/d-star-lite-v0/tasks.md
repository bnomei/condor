# Tasks -- d-star-lite-v0

Meta:
- Spec: d-star-lite-v0 -- first descendant on the shared dynamic replanning
  lane
- Depends on: `dynamic-replanning-foundation-v0`
- Global scope:
  - `artifacts/benchmark-reports/`
  - `docs/`
  - `examples/`
  - `src/`
  - `tests/`

## In Progress

- (none)

## Blocked

- (none)

## Todo

- (none)

## Done

- [x] T001: add the first bounded `DStarLite` descendant on the shared
  `GridReplanner` contract without redesigning the current replanning public
  surface (owner: unassigned) (scope: `src/`) (depends: -)
  - Covers: R001, R002, R006
  - Verification_mode: mayor
  - DoD:
    - the crate exposes `DStarLite` as a second concrete replanner on the
      existing contract
    - the implementation preserves exact path-cost and explicit no-path
      semantics on the current integer 4-way grid model
    - the packet introduces no `FieldDStar`, moving-goal, or interpolation
      work
  - Validation:
    - `cargo test`
  - Reuse_targets:
    - `src/replanning.rs`
    - `src/algorithms/lifelong_planning_astar.rs`
    - `src/search.rs`
  - Escalate_if:
    - the smallest honest `DStarLite` packet requires reverse-search-specific
      API changes instead of reusing the current replanning contract

- [x] T002: extend deterministic replanning coverage so `DStarLite` and
  `LifelongPlanningAStar` are both judged on the same repo-tracked update
  traces and expected outcomes (owner: unassigned) (scope: `tests/`)
  (depends: T001)
  - Covers: R002, R003, R005
  - Verification_mode: mayor
  - DoD:
    - the existing update-trace pack is reused without a fixture-format change
    - shared tests assert exact-cost and no-path parity for `DStarLite`
    - the current `LifelongPlanningAStar` coverage stays green on the same
      pack
  - Validation:
    - `cargo test`
  - Reuse_targets:
    - `tests/dynamic_replanning_v0.rs`
    - `fixtures/replan_trace_pack_v0.toml`
    - `tests/support/mod.rs`
  - Escalate_if:
    - the starter trace pack is too narrow to distinguish descendant behavior
      honestly without a separate fixture-widening packet first

- [x] T003: generalize the replanning capture/report surface so it can emit a
  canonical `DStarLite` trace artifact without changing the current
  cold-start-versus-repair schema, then document the remaining deferred
  descendants (owner: unassigned) (scope:
  `artifacts/benchmark-reports/`, `docs/`, `examples/`) (depends: T001, T002)
  - Covers: R003, R004, R005, R006
  - Verification_mode: mayor
  - DoD:
    - `examples/capture_replan_report.rs` can select the replanner instead of
      staying hard-coded to `LifelongPlanningAStar`
    - a canonical `DStarLite` trace artifact exists beside the current
      `LifelongPlanningAStar` artifact
    - docs keep `FieldDStar` and movement-model widening explicitly deferred
  - Validation:
    - `cargo test`
    - `cargo fmt --all`
    - `cargo clippy --all-targets --all-features -- -D warnings`
  - Reuse_targets:
    - `examples/capture_replan_report.rs`
    - `artifacts/benchmark-reports/lpa-star-replan-trace-pack-v0-alpha.json`
    - `docs/benchmark-harness-v0.md`
  - Escalate_if:
    - the current trace-report shape lacks the information needed to judge a
      second replanning descendant honestly
