# Tasks -- field-d-star-v0

Meta:
- Spec: field-d-star-v0 -- first descendant on the shared interpolated dynamic
  replanning lane
- Depends on:
  - dynamic-replanning-foundation-v0
  - d-star-lite-v0
  - interpolated-replanning-foundation-v0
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

- [x] T001: add the first bounded `FieldDStar` descendant on the shared
  interpolated replanning contract without redesigning the current
  request/result/path surface or mutating the integer replanning lane in place
  (owner: worker:codex) (scope: `src/`) (depends: -)
  - Covers: R001, R002, R006
  - Verification_mode: mayor
  - Started_at: 2026-03-15T20:12:49Z
  - Finished_at: 2026-03-15T20:16:00Z
  - DoD:
    - the crate exposes `FieldDStar` as a concrete interpolated replanner on
      the landed public interpolated replanning contract
    - the implementation preserves deterministic float-cost semantics and
      explicit invalid/no-path outcomes on the current interpolated lane
    - the packet introduces no moving-goal policy, partial-path behavior, or
      further contract redesign
  - Validation:
    - `cargo test`
    - `cargo fmt --all`
    - `cargo clippy --all-targets --all-features -- -D warnings`
  - Reuse_targets:
    - `src/replanning.rs`
    - `src/algorithms/d_star_lite.rs`
    - `src/any_angle.rs`
  - Escalate_if:
    - the smallest honest `FieldDStar` packet still requires another
      interpolated request/result/path redesign
    - the current deterministic interpolated model is insufficient to express
      `FieldDStar` without first reopening surface design

- [x] T002: extend deterministic interpolated replanning coverage so
  `FieldDStar` is judged on the same repo-tracked interpolated traces and
  expected outcomes already used by the foundation packet
  (owner: worker:codex) (scope: `tests/`) (depends: T001)
  - Covers: R002, R003, R005
  - Verification_mode: mayor
  - Started_at: 2026-03-16T08:15:43Z
  - Finished_at: 2026-03-16T08:15:43Z
  - DoD:
    - the existing interpolated update-trace pack is reused without a fixture-
      format redesign
    - shared tests assert float-cost, invalid, and no-path outcomes for
      `FieldDStar`
    - the current interpolated foundation coverage remains green on the same
      pack
  - Validation:
    - `cargo test`
  - Reuse_targets:
    - `tests/interpolated_replanning_foundation_v0.rs`
    - `fixtures/interpolated_replan_trace_pack_v0.toml`
    - `tests/dynamic_replanning_v0.rs`
  - Escalate_if:
    - the starter interpolated trace pack is too narrow to judge descendant
      behavior honestly without a separate fixture-widening packet first

- [x] T003: extend the interpolated replanning capture/report surface so it
  can emit a canonical `FieldDStar` trace artifact without changing the
  current interpolated trace schema, then document the remaining deferred
  descendants (owner: worker:codex) (scope:
  `artifacts/benchmark-reports/`, `docs/`, `examples/`) (depends: T001, T002)
  - Covers: R003, R004, R005, R006
  - Verification_mode: mayor
  - Started_at: 2026-03-16T08:15:43Z
  - Finished_at: 2026-03-16T08:15:43Z
  - DoD:
    - `examples/capture_replan_report.rs` can select `FieldDStar` on the
      interpolated lane instead of staying foundation-only there
    - a canonical `FieldDStar` interpolated trace artifact exists beside the
      current interpolated-foundation report artifact
    - docs keep moving-goal variants and broader replanning rebundling
      explicitly deferred
  - Validation:
    - `cargo test`
    - `cargo run --example capture_replan_report -- field-d-star`
    - `cargo clean`
    - `cargo fmt --all`
    - `cargo clippy --all-targets --all-features -- -D warnings`
  - Reuse_targets:
    - `examples/capture_replan_report.rs`
    - `artifacts/benchmark-reports/interpolated-replanning-foundation-interpolated-replan-trace-pack-v0-alpha.json`
    - `docs/benchmark-harness-v0.md`
  - Escalate_if:
    - the current interpolated trace-report shape lacks the information needed
      to judge the first descendant honestly
