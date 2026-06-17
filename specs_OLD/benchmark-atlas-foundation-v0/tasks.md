# Tasks -- benchmark-atlas-foundation-v0

Meta:
- Spec: benchmark-atlas-foundation-v0 -- external benchmark atlas ingestion,
  canonical subset freezing, and benchmark/report widening for atlas-backed
  grid packs plus the first exact navmesh benchmark pack
- Depends on: `benchmark-candidate-wave-reporting-v0`, `polyanya-v0`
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

- [x] T003: freeze the first canonical atlas-backed subsets and the first exact
  navmesh benchmark pack, then capture starter canonical artifacts and docs so
  later any-angle, practical-navmesh, and hierarchical work can reuse them
  directly (owner: mayor) (scope: `artifacts/benchmark-reports/`,
  `docs/`, `fixtures/`, `tests/`) (depends: T001, T002)
  - Started: `2026-03-15T11:55:42Z`
  - Completed: `2026-03-15T11:55:42Z`
  - Covers: R004, R005, R006
  - Verification_mode: mayor
  - DoD:
    - at least one atlas-backed Condor subset is frozen with explicit source
      lineage and benchmark semantics
    - a dedicated exact navmesh benchmark pack exists and captures the current
      exact navmesh lane honestly
    - docs state that leaderboard UI and MAPF remain deferred
  - Validation:
    - `cargo test`
    - `cargo fmt --all`
    - `cargo clippy --all-targets --all-features -- -D warnings`
  - Reuse_targets:
    - `fixtures/navmesh_pack_v0.toml`
    - `tests/continuous_benchmark_capture_v0.rs`
    - `README.md`
  - Escalate_if:
    - the current exact navmesh lane lacks enough corpus breadth to support any
      honest navmesh benchmark pack without a separate corpus packet first

- [x] T002: widen benchmark selection, capture, and comparison so atlas-backed
  grid packs and dedicated navmesh benchmark packs fit the same report-support
  pipeline instead of staying outside the current closed pack enum (owner:
  mayor) (scope: `benches/`, `examples/`, `src/`, `tests/`) (depends:
  T001)
  - Started: `2026-03-15T11:55:42Z`
  - Completed: `2026-03-15T11:55:42Z`
  - Covers: R003
  - Verification_mode: mayor
  - DoD:
    - benchmark selection is no longer hard-coded to only `uniform`,
      `weighted`, and `continuous`
    - capture and comparison support atlas-backed packs and navmesh packs
      without regressing current report artifacts
    - comparable metadata validation remains centralized
  - Validation:
    - `cargo test`
  - Reuse_targets:
    - `benches/baseline.rs`
    - `examples/capture_benchmark_report.rs`
    - `examples/support/benchmark_report_support.rs`
  - Escalate_if:
    - widening the pack/report pipeline forces a breaking report-schema rewrite
      that should be split into a separate harness packet first

- [x] T001: add atlas-ingest and provenance-normalization surfaces for Moving
  AI source material so Condor can freeze small canonical subsets without
  pretending the raw octile contract already matches the current 4-way grid
  lane (owner: mayor) (scope: `docs/`, `fixtures/`, `src/`) (depends: -)
  - Started: `2026-03-15T11:55:42Z`
  - Completed: `2026-03-15T11:55:42Z`
  - Covers: R001, R002, R005
  - Verification_mode: mayor
  - DoD:
    - atlas source material can be described in repo-tracked normalized
      metadata with explicit provenance
    - Condor subset manifests record both source and Condor benchmark
      movement/cost semantics
    - the current synthetic scenario packs stay intact
  - Validation:
    - `cargo test`
  - Reuse_targets:
    - `src/benchmark_scenario_pack.rs`
    - `docs/map-corpus-v0.md`
    - `docs/benchmark-harness-v0.md`
  - Escalate_if:
    - the smallest honest atlas ingest still requires an 8-way public API
      before any normalized subset can be represented
