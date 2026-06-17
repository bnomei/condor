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

- (none)

## Done

- [x] T001: extract shared benchmark-report loading/validation support and add
  a portfolio-summary example that accepts two or more canonical reports
  (owner: codex) (scope: `examples/`) (depends: -)
  - Covers: R001, R002, R003, R004, R005
  - Verification_status: passed
  - Validation: `cargo test`; `cargo check --benches --examples`; `cargo run --example summarize_benchmark_portfolio -- artifacts/benchmark-reports/portfolio-summary-scenario-pack-v0-alpha.md artifacts/benchmark-reports/bfs-scenario-pack-v0-alpha.json artifacts/benchmark-reports/astar-scenario-pack-v0-alpha.json artifacts/benchmark-reports/bidirectional-bfs-scenario-pack-v0-alpha.json`; `cargo fmt --all`; `cargo clippy --all-targets --all-features -- -D warnings`

- [x] T002: generate and track the first canonical three-algorithm portfolio
  summary artifact for the frozen `v0` pack (owner: codex) (scope:
  `artifacts/benchmark-reports/`) (depends: T001)
  - Covers: R006
  - Verification_status: passed
  - Validation: `cargo run --example summarize_benchmark_portfolio -- artifacts/benchmark-reports/portfolio-summary-scenario-pack-v0-alpha.md artifacts/benchmark-reports/bfs-scenario-pack-v0-alpha.json artifacts/benchmark-reports/astar-scenario-pack-v0-alpha.json artifacts/benchmark-reports/bidirectional-bfs-scenario-pack-v0-alpha.json`; `cargo fmt --all`; `cargo clippy --all-targets --all-features -- -D warnings`
