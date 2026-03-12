# Tasks -- benchmark-candidate-wave-reporting-v0

Meta:
- Spec: benchmark-candidate-wave-reporting-v0 -- same-algorithm candidate-wave benchmark reporting
- Depends on: `benchmark-portfolio-summary-v0`
- Global scope:
  - `examples/`
  - `tests/`
  - `artifacts/benchmark-reports/`

## In Progress

- (none)

## Blocked

- (none)

## Todo

- (none)

## Done

- [x] T001: extract shared comparable-report validation and add a
  candidate-wave comparison example that accepts same-algorithm baseline and
  candidate labels (owner: codex) (scope: `examples/`) (depends: -)
  - Covers: R001, R002, R003, R004, R005
  - Verification_status: passed
  - Validation: `cargo test`; `cargo check --benches --examples`; `cargo fmt --all`; `cargo clippy --all-targets --all-features -- -D warnings`

- [x] T002: add deterministic verification for same-algorithm candidate-wave
  reporting without regressing the distinct-algorithm portfolio rule (owner:
  codex) (scope: `tests/`, `examples/`) (depends: T001)
  - Covers: R003, R004, R005
  - Verification_status: passed
  - Validation: `cargo test`; `cargo fmt --all`; `cargo clippy --all-targets --all-features -- -D warnings`

- [x] T003: generate and track the first canonical weighted `AStar`
  incumbent-versus-candidate artifact for the preserved `C039` wave
  (owner: codex) (scope: `artifacts/benchmark-reports/`) (depends: T001)
  - Covers: R006
  - Verification_status: passed
  - Validation: `cargo run --example compare_candidate_benchmark_reports -- artifacts/benchmark-reports/astar-weighted-benchmark-pack-v0-alpha.json artifacts/benchmark-reports/astar-weighted-benchmark-pack-v0-c039.json alpha c039-cost-first artifacts/benchmark-reports/astar-weighted-benchmark-pack-v0-alpha-vs-c039-candidate.md`; `cargo fmt --all`; `cargo clippy --all-targets --all-features -- -D warnings`
