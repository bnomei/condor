# Tasks -- fallback-replanning-foundation-v0

Meta:
- Spec: fallback-replanning-foundation-v0 -- shared degenerate fallback result
  surface on the interpolated replanning lane
- Depends on:
  - interpolated-replanning-foundation-v0
  - moving-goal-replanning-foundation-v0
  - partial-path-replanning-foundation-v0
- Global scope:
  - `src/`
  - `fixtures/`
  - `examples/`
  - `tests/`
  - `docs/`
  - `artifacts/benchmark-reports/`

## In Progress

- None.

## Blocked

- None.

## Todo

- None.

## Done

- [x] T001: add the shared fallback result surface and deterministic helper on
  the interpolated replanning lane (owner: mayor) (scope: `src/replanning.rs`,
  `src/lib.rs`) (depends: -) (Covers: R001, R002, R005, R006)
  - DoD:
    - `InterpolatedSearchResult` exposes one explicit `Fallback` variant
    - one reusable deterministic helper computes the degenerate fallback path
      on the current interpolated lane
    - the integer `GridReplanner` lane remains untouched
  - Validation:
    - `cargo test --test fallback_replanning_foundation_v0`

- [x] T002: add deterministic fallback trace coverage across fixed-goal and
  mutable-goal interpolated surfaces (owner: mayor) (scope: `fixtures/`,
  `tests/`) (depends: T001) (Covers: R003, R005, R006)
  - DoD:
    - one dedicated fallback trace pack exists
    - foundation validation covers fixed-goal and moving-goal fallback steps
      on the same packet
    - existing fixed-goal, moving-goal, and partial-path packs remain explicit
      and do not silently change semantics
  - Validation:
    - `cargo test --test fallback_replanning_foundation_v0`

- [x] T003: widen interpolated capture/reporting for the fallback foundation
  packet and record the canonical artifact (owner: mayor) (scope: `examples/`,
  `docs/`, `artifacts/benchmark-reports/`) (depends: T001, T002)
  (Covers: R004, R005, R006)
  - DoD:
    - `capture_replan_report` can emit one canonical fallback foundation
      artifact
    - benchmark/docs surfaces keep direct descendant fallback behavior
      explicitly deferred
  - Validation:
    - `cargo run --example capture_replan_report -- fallback-foundation`
    - `cargo fmt --all`
    - `cargo clippy --all-targets --all-features -- -D warnings`
