# Tasks -- benchmark-portfolio-summary-v0

Meta:
- Spec: benchmark-portfolio-summary-v0 -- canonical multi-algorithm benchmark summary
- Depends on: `algorithm-comparison-benchmark-v0`, `bidirectional-bfs-v0`
- Global scope:
  - `examples/`
  - `artifacts/benchmark-reports/`

## In Progress

- (none)

## Blocked

- (none)

## Todo

- [ ] T001: extract shared benchmark-report loading/validation support and add a portfolio-summary example that accepts two or more canonical reports (owner: unassigned) (scope: `examples/`) (depends: -)
  - Covers: R001, R002, R003, R004, R005
  - Context: the benchmark lane now has three canonical algorithm reports, and pairwise-only summaries no longer answer the family-winner question cleanly.
  - Reuse_targets: `examples/compare_benchmark_reports.rs`; `artifacts/benchmark-reports/bfs-scenario-pack-v0-alpha.json`; `artifacts/benchmark-reports/astar-scenario-pack-v0-alpha.json`; `artifacts/benchmark-reports/bidirectional-bfs-scenario-pack-v0-alpha.json`
  - Autonomy: high
  - Risk: low
  - Complexity: medium
  - Bundle_with: T002
  - Verification_mode: mayor
  - DoD: a new example can summarize a portfolio of canonical benchmark reports into one markdown artifact, and pairwise comparison still uses the shared validation path.
  - Validation: `cargo test`; `cargo check --benches --examples`; `cargo run --example summarize_benchmark_portfolio -- artifacts/benchmark-reports/portfolio-summary-scenario-pack-v0-alpha.md artifacts/benchmark-reports/bfs-scenario-pack-v0-alpha.json artifacts/benchmark-reports/astar-scenario-pack-v0-alpha.json artifacts/benchmark-reports/bidirectional-bfs-scenario-pack-v0-alpha.json`; `cargo fmt --all`; `cargo clippy --all-targets --all-features -- -D warnings`
  - Escalate if: the summary needs a report-schema change instead of reusing the canonical JSON artifacts.

- [ ] T002: generate and track the first canonical three-algorithm portfolio summary artifact for the frozen `v0` pack (owner: unassigned) (scope: `artifacts/benchmark-reports/`) (depends: T001)
  - Covers: R006
  - Context: the new summary tooling is only useful if the repo keeps one durable portfolio artifact alongside the existing pairwise views.
  - Reuse_targets: `artifacts/benchmark-reports/bfs-scenario-pack-v0-alpha.json`; `artifacts/benchmark-reports/astar-scenario-pack-v0-alpha.json`; `artifacts/benchmark-reports/bidirectional-bfs-scenario-pack-v0-alpha.json`
  - Autonomy: high
  - Risk: low
  - Complexity: low
  - Verification_mode: mayor
  - DoD: `artifacts/benchmark-reports/portfolio-summary-scenario-pack-v0-alpha.md` exists and is generated from the canonical three-algorithm report set.
  - Validation: `cargo run --example summarize_benchmark_portfolio -- artifacts/benchmark-reports/portfolio-summary-scenario-pack-v0-alpha.md artifacts/benchmark-reports/bfs-scenario-pack-v0-alpha.json artifacts/benchmark-reports/astar-scenario-pack-v0-alpha.json artifacts/benchmark-reports/bidirectional-bfs-scenario-pack-v0-alpha.json`; `cargo fmt --all`; `cargo clippy --all-targets --all-features -- -D warnings`
  - Escalate if: the summary output needs a new benchmark capture wave or a wider benchmark-harness redesign before it can stay canonical.
