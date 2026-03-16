# Tasks -- field-d-star-moving-goal-v0

Meta:
- Spec: field-d-star-moving-goal-v0 -- first moving-goal descendant on the
  landed interpolated replanning lane
- Depends on:
  - field-d-star-v0
  - moving-goal-replanning-foundation-v0
- Global scope:
  - artifacts/benchmark-reports/
  - docs/
  - examples/
  - src/
  - tests/

## In Progress

- (none)

## Blocked

- (none)

## Todo

- (none)

## Done

- [x] T001: add the first bounded moving-goal `FieldDStar` descendant on the
  landed interpolated mutable-goal contract while preserving the fixed-goal
  `FieldDStar` lane and avoiding any integer-lane widening
  (owner: mayor) (scope: `src/`) (depends: -)
  - Covers: R001, R002, R005, R006
  - Verification_mode: mayor
  - DoD:
    - `FieldDStar` implements the landed mutable-goal interpolated contract
      without reopening the fixed-goal interpolated surface
    - moving-goal replans preserve explicit found, no-path, and invalid-goal
      outcomes on the current float-cost model
    - the packet introduces no mutable-start policy, partial-path behavior, or
      integer replanning-lane widening
  - Validation:
    - `cargo test --test field_d_star_moving_goal_v0`
  - Reuse_targets:
    - `src/algorithms/field_d_star.rs`
    - `src/replanning.rs`
    - `src/algorithms/d_star_lite.rs`
  - Read_allowlist:
    - `specs/field-d-star-moving-goal-v0/`
    - `specs/field-d-star-v0/`
    - `specs/moving-goal-replanning-foundation-v0/`
    - `src/algorithms/field_d_star.rs`
    - `src/replanning.rs`
    - `docs/grand-plan-v1.md`
  - Escalate_if:
    - the smallest honest moving-goal descendant still requires another
      request/result-path redesign
    - preserving fixed-goal `FieldDStar` coexistence forces broader
      request-motion policy into the same packet

- [x] T002: extend deterministic moving-goal replanning coverage so
  `FieldDStar` is judged on the same repo-tracked moving-goal traces and
  expected outcomes already used by the foundation packet
  (owner: mayor) (scope: `tests/`) (depends: T001)
  - Covers: R002, R003, R005
  - Verification_mode: mayor
  - DoD:
    - the existing moving-goal trace pack is reused without a fixture-format
      redesign
    - shared tests assert float-cost, invalid-goal, and no-path outcomes for
      moving-goal `FieldDStar`
    - fixed-goal `FieldDStar` coverage remains the explicit sibling lane
  - Validation:
    - `cargo test --test field_d_star_moving_goal_v0`
  - Reuse_targets:
    - `tests/moving_goal_replanning_foundation_v0.rs`
    - `tests/field_d_star_v0.rs`
    - `fixtures/interpolated_moving_goal_replan_trace_pack_v0.toml`
  - Read_allowlist:
    - `specs/field-d-star-moving-goal-v0/`
    - `specs/moving-goal-replanning-foundation-v0/`
    - `tests/moving_goal_replanning_foundation_v0.rs`
    - `tests/field_d_star_v0.rs`
  - Escalate_if:
    - the landed moving-goal foundation traces are too narrow to judge the
      first descendant honestly without another fixture-widening packet

- [x] T003: extend the moving-goal replanning capture/report surface so it
  can emit a canonical moving-goal `FieldDStar` artifact and document the
  remaining deferred descendants
  (owner: mayor) (scope: `artifacts/benchmark-reports/`, `docs/`, `examples/`) (depends: T001, T002)
  - Covers: R003, R004, R005, R006
  - Verification_mode: mayor
  - DoD:
    - `examples/capture_replan_report.rs` can select moving-goal
      `FieldDStar` on the moving-goal interpolated lane
    - a canonical moving-goal `FieldDStar` trace artifact exists beside the
      moving-goal foundation report artifact
    - docs keep mutable-start policy, partial-path/fallback work, broader
      replanning rebundling, and broader practical-navmesh policy families
      explicitly deferred
  - Validation:
    - `cargo test --test field_d_star_moving_goal_v0`
    - `cargo run --example capture_replan_report -- field-d-star-moving-goal`
    - `cargo fmt --all`
    - `cargo clippy --all-targets --all-features -- -D warnings`
  - Reuse_targets:
    - `examples/capture_replan_report.rs`
    - `docs/benchmark-harness-v0.md`
    - `artifacts/benchmark-reports/moving-goal-foundation-interpolated-moving-goal-replan-trace-pack-v0-alpha.json`
  - Read_allowlist:
    - `specs/field-d-star-moving-goal-v0/`
    - `specs/moving-goal-replanning-foundation-v0/`
    - `examples/capture_replan_report.rs`
    - `docs/benchmark-harness-v0.md`
    - `docs/grand-plan-v1.md`
  - Escalate_if:
    - the current moving-goal trace/report shape lacks the information needed
      to judge the first descendant honestly
