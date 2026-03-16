# Tasks -- partial-path-replanning-foundation-v0

Meta:
- Spec: partial-path-replanning-foundation-v0 -- shared partial-path result
  surface on the interpolated replanning lane
- Depends on:
  - interpolated-replanning-foundation-v0
  - moving-goal-replanning-foundation-v0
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

- [x] T001: add the shared partial-path result surface and deterministic helper
  on the interpolated replanning lane (owner: mayor) (scope: `src/replanning.rs`,
  `src/lib.rs`) (depends: -) (Covers: R001, R002, R005, R006)
  - DoD:
    - `InterpolatedSearchResult` exposes one explicit `PartialPath` variant
    - one reusable deterministic helper computes the best partial path on the
      current interpolated lane
    - the integer `GridReplanner` lane remains untouched
  - Validation:
    - `cargo test --test partial_path_replanning_foundation_v0`

- [x] T002: add deterministic partial-path trace coverage across fixed-goal and
  mutable-goal interpolated surfaces (owner: mayor) (scope: `fixtures/`,
  `tests/`) (depends: T001) (Covers: R003, R005, R006)
  - DoD:
    - one dedicated partial-path trace pack exists
    - foundation validation covers fixed-goal and moving-goal partial-path
      steps on the same packet
    - existing fixed-goal and moving-goal packs remain explicit and do not
      silently change semantics
  - Validation:
    - `cargo test --test partial_path_replanning_foundation_v0`

- [x] T003: widen interpolated capture/reporting for the partial-path
  foundation packet and record the canonical artifact (owner: mayor)
  (scope: `examples/`, `docs/`, `artifacts/benchmark-reports/`) (depends: T001,
  T002) (Covers: R004, R005, R006)
  - DoD:
    - `capture_replan_report` can emit one canonical partial-path foundation
      artifact
    - benchmark/docs surfaces keep fallback explicitly deferred
  - Validation:
    - `cargo run --example capture_replan_report -- partial-path-foundation`
    - `cargo fmt --all`
    - `cargo clippy --all-targets --all-features -- -D warnings`
