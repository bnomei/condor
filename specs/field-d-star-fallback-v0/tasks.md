# Tasks -- field-d-star-fallback-v0

Meta:
- Spec: field-d-star-fallback-v0 -- direct `FieldDStar` descendant on the
  landed fallback interpolated replanning surface
- Depends on:
  - field-d-star-v0
  - field-d-star-moving-goal-v0
  - field-d-star-partial-path-v0
  - fallback-replanning-foundation-v0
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

- [x] T001: reuse the landed fallback result/helper surface inside
  `FieldDStar` without changing the fixed-goal or moving-goal public contract
  shape (owner: mayor) (scope: `src/algorithms/field_d_star.rs`) (depends: -)
  (Covers: R001, R002, R005, R006)
  - DoD:
    - `FieldDStar` returns `Fallback` exactly when only the degenerate
      start-only fallback witness remains
    - multi-point unreachable progress stays `PartialPath`
    - fixed-goal and moving-goal `FieldDStar` coexistence remains explicit
  - Validation:
    - `cargo test --test field_d_star_fallback_v0`

- [x] T002: add deterministic descendant validation on the landed fallback
  trace pack (owner: mayor) (scope: `tests/`) (depends: T001)
  (Covers: R003, R005, R006)
  - DoD:
    - one dedicated descendant test reuses the landed fallback trace pack
    - invalid-goal and partial-path remain distinct from fallback
  - Validation:
    - `cargo test --test field_d_star_fallback_v0`

- [x] T003: widen interpolated capture/reporting for the fallback descendant
  and record the canonical artifact (owner: mayor) (scope: `examples/`,
  `docs/`, `artifacts/benchmark-reports/`) (depends: T001, T002)
  (Covers: R004, R005, R006)
  - DoD:
    - `capture_replan_report` can emit one canonical fallback `FieldDStar`
      artifact
    - benchmark/docs surfaces keep broader post-cost-aware practical-navmesh
      work deferred
  - Validation:
    - `cargo run --example capture_replan_report -- field-d-star-fallback`
    - `cargo fmt --all`
    - `cargo clippy --all-targets --all-features -- -D warnings`
