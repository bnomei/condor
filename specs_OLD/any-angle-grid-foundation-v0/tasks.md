# Tasks -- any-angle-grid-foundation-v0

Meta:
- Spec: any-angle-grid-foundation-v0 -- dedicated any-angle grid contract plus
  the first `ThetaStar` packet
- Depends on: `benchmark-atlas-foundation-v0`
- Global scope:
  - `artifacts/benchmark-reports/`
  - `benches/`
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

- [x] T003: add deterministic any-angle fixtures and a distinct any-angle
  benchmark/report pack so the first `ThetaStar` wave has both exact toy proofs
  and reusable benchmark surfaces (owner: mayor) (scope:
  `artifacts/benchmark-reports/`, `benches/`, `docs/`, `examples/`,
  `fixtures/`, `tests/`) (depends: T001, T002)
  - Started: `2026-03-15T11:55:42Z`
  - Completed: `2026-03-15T11:55:42Z`
  - Covers: R003, R004, R006
  - Verification_mode: mayor
  - DoD:
    - small fixtures assert geometric legality and exact cost on hand-auditable
      any-angle scenes
    - benchmark/report capture uses a distinct any-angle pack contract
    - current 4-way validators and packs stay unchanged
  - Validation:
    - `cargo test`
    - `cargo fmt --all`
    - `cargo clippy --all-targets --all-features -- -D warnings`
  - Reuse_targets:
    - `tests/support/mod.rs`
    - `examples/capture_benchmark_report.rs`
    - `fixtures/benchmark_scenario_pack_v0.toml`
  - Escalate_if:
    - honest any-angle benchmarking cannot start before atlas-backed octile
      subsets from `benchmark-atlas-foundation-v0` exist

- [x] T002: implement `ThetaStar` as the first any-angle algorithm on the new
  contract while preserving the declared no-corner-cut semantics (owner:
  mayor) (scope: `src/`) (depends: T001)
  - Started: `2026-03-15T11:55:42Z`
  - Completed: `2026-03-15T11:55:42Z`
  - Covers: R002, R005, R006
  - Verification_mode: mayor
  - DoD:
    - `ThetaStar` is publicly exposed on the any-angle lane
    - returned paths are any-angle polylines rather than cardinal cell traces
    - the packet does not implement `LazyThetaStar`, `Anya`, or `FieldDStar`
  - Validation:
    - `cargo test`
  - Reuse_targets:
    - `src/algorithms/astar.rs`
    - `src/point.rs`
  - Escalate_if:
    - the first honest implementation requires a broader octile grid contract
      split before `ThetaStar` itself can be bounded

- [x] T001: add a dedicated any-angle grid contract with float-cost path/result
  types plus line-of-sight helpers so the lane no longer depends on the
  cardinal-only `Pathfinder` surface (owner: mayor) (scope: `src/`)
  (depends: -)
  - Started: `2026-03-15T11:55:42Z`
  - Completed: `2026-03-15T11:55:42Z`
  - Covers: R001, R002, R005
  - Verification_mode: mayor
  - DoD:
    - a public any-angle grid contract exists separate from the current 4-way
      `Pathfinder`
    - the lane has explicit line-of-sight helpers for its movement rule
    - the contract is shaped so later `LazyThetaStar` and `Anya` packets can
      reuse it
  - Validation:
    - `cargo test`
  - Reuse_targets:
    - `src/continuous.rs`
    - `src/polygonal.rs`
    - `src/search.rs`
  - Escalate_if:
    - the smallest honest contract still requires mutating the current 4-way
      public API instead of opening a sibling lane
