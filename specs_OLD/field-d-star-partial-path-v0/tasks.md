# Tasks -- field-d-star-partial-path-v0

Meta:
- Spec: field-d-star-partial-path-v0 -- first direct partial-path descendant on
  the landed interpolated replanning surface
- Depends on:
  - field-d-star-v0
  - field-d-star-moving-goal-v0
  - partial-path-replanning-foundation-v0
- Global scope:
  - `src/`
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

- [x] T001: make `FieldDStar` reuse the landed shared partial-path helper on
  the interpolated fixed-goal and mutable-goal lanes (owner: unassigned)
  (scope: `src/algorithms/field_d_star.rs`, `src/lib.rs`) (depends: -)
  (Covers: R001, R002, R005, R006)
  - DoD:
    - `FieldDStar` returns `PartialPath` on the landed shared surface when the
      goal is unreachable but a deterministic partial path exists
    - fixed-goal and mutable-goal coexistence remains explicit
  - Validation:
    - `cargo test --test field_d_star_partial_path_v0`

- [x] T002: extend deterministic descendant coverage and capture/reporting on
  the landed partial-path substrate (owner: unassigned) (scope: `tests/`,
  `examples/`, `docs/`, `artifacts/benchmark-reports/`) (depends: T001)
  (Covers: R003, R004, R005, R006)
  - DoD:
    - descendant tests reuse the landed partial-path trace pack
    - one canonical descendant artifact is captured
    - fallback remains explicitly deferred in docs/control-plane notes
  - Validation:
    - `cargo test --test field_d_star_partial_path_v0`
    - `cargo run --example capture_replan_report -- field-d-star-partial-path`
    - `cargo fmt --all`
    - `cargo clippy --all-targets --all-features -- -D warnings`
