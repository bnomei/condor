# Tasks -- moving-goal-replanning-foundation-v0

Meta:
- Spec: moving-goal-replanning-foundation-v0 -- explicit mutable-goal surface
  before any moving-goal interpolated descendant
- Depends on:
  - interpolated-replanning-foundation-v0
  - field-d-star-v0
- Global scope:
  - specs/moving-goal-replanning-foundation-v0/
  - src/
  - fixtures/
  - examples/
  - tests/
  - docs/

## In Progress

- (none)

## Blocked

- (none)

## Todo

- (none)

## Done

- [x] T001: add the explicit mutable-goal operation on the interpolated
  replanning contract while preserving coexistence with the current fixed-goal
  lane (owner: mayor) (scope: src/replanning.rs, src/lib.rs, src/) (depends: -)
  - Covers: R001, R002, R005, R006, R007
  - Verification_mode: mayor
  - DoD:
    - the interpolated replanning surface exposes one explicit goal-update
      operation for already-initialized replanners
    - goal updates are distinct from cell/cost updates and do not require
      private descendant-only side channels
    - the current fixed-goal interpolated contract remains explicit and usable
      alongside the widened mutable-goal surface
  - Validation:
    - cargo test --test moving_goal_replanning_foundation_v0
  - Reuse_targets:
    - src/replanning.rs
    - src/algorithms/field_d_star.rs
    - src/search.rs
  - Read_allowlist:
    - specs/moving-goal-replanning-foundation-v0/
    - specs/interpolated-replanning-foundation-v0/
    - specs/field-d-star-v0/
    - src/replanning.rs
    - src/algorithms/field_d_star.rs
    - docs/grand-plan-v1.md
  - Escalate_if:
    - the smallest honest moving-goal surface still requires widening the
      integer `GridReplanner` lane
    - mutable-goal semantics force a broader result-shape redesign instead of
      coexisting with the current interpolated result surface
- [x] T002: add deterministic moving-goal traces plus explicit capture/report
  support for the widened interpolated lane (owner: mayor) (scope: fixtures/, examples/, tests/, docs/) (depends: T001)
  - Covers: R003, R004, R006, R007
  - Verification_mode: mayor
  - DoD:
    - repo-tracked moving-goal traces exist with explicit goal-update steps and
      expected found/no-path/invalid-goal outcomes on tiny grids
    - capture/reporting distinguishes fixed-goal and moving-goal interpolated
      traces explicitly
    - docs keep direct moving-goal `FieldDStar`, mutable-start policy,
      partial-path/fallback, and broader rebundling deferred until this
      foundation lands
  - Validation:
    - cargo test --test moving_goal_replanning_foundation_v0
    - cargo run --example capture_replan_report -- moving-goal-foundation
    - cargo clean
    - cargo fmt --all
    - cargo clippy --all-targets --all-features -- -D warnings
  - Reuse_targets:
    - examples/capture_replan_report.rs
    - tests/field_d_star_v0.rs
    - docs/benchmark-harness-v0.md
  - Read_allowlist:
    - specs/moving-goal-replanning-foundation-v0/
    - specs/interpolated-replanning-foundation-v0/
    - specs/field-d-star-v0/
    - examples/capture_replan_report.rs
    - tests/field_d_star_v0.rs
    - docs/benchmark-harness-v0.md
    - docs/grand-plan-v1.md
  - Escalate_if:
    - deterministic moving-goal validation cannot be expressed without
      widening the current trace/report model beyond one bounded lane packet
    - the smallest honest capture/report change still forces partial-path or
      mutable-start policy into the same packet
