# C004 Benchmark Portfolio Summary Keep

Captured for `benchmark-harness-foundation/C004`.

## Hypothesis

If the benchmark lane already has three canonical reports on the same frozen
uniform pack, then the highest-leverage next harness packet is a durable
portfolio summary artifact rather than another pairwise-only comparison or a
fresh schema change.

## Validation

- inspect `specs/benchmark-portfolio-summary-v0/requirements.md`
- inspect `specs/benchmark-portfolio-summary-v0/design.md`
- inspect `examples/support/benchmark_report_support.rs`
- inspect `examples/compare_benchmark_reports.rs`
- inspect `examples/summarize_benchmark_portfolio.rs`
- `cargo test`
- `cargo check --benches --examples`
- `cargo run --example summarize_benchmark_portfolio -- artifacts/benchmark-reports/portfolio-summary-scenario-pack-v0-alpha.md artifacts/benchmark-reports/bfs-scenario-pack-v0-alpha.json artifacts/benchmark-reports/astar-scenario-pack-v0-alpha.json artifacts/benchmark-reports/bidirectional-bfs-scenario-pack-v0-alpha.json`
- `cargo fmt --all`
- `cargo clippy --all-targets --all-features -- -D warnings`

## Results

Validated and closed the dormant `benchmark-portfolio-summary-v0` packet:

- `examples/support/benchmark_report_support.rs` already centralizes report
  loading, metadata comparability checks, and result-consistency validation.
- `examples/compare_benchmark_reports.rs` already reuses that shared helper.
- `examples/summarize_benchmark_portfolio.rs` already renders a multi-report
  markdown summary.
- `artifacts/benchmark-reports/portfolio-summary-scenario-pack-v0-alpha.md`
  regenerates cleanly from the canonical `bfs`, `astar`, and
  `bidirectional-bfs` reports.

The canonical summary now answers the family-winner question directly:

- overall winner: `AStar` on `4/5` scenarios
- remaining specialist uniform win: `Bfs` on `synthetic-rooms`
- no report-schema or benchmark-pack change was needed

## Decision

- Keep `benchmark-portfolio-summary-v0`.
- Treat the portfolio summary artifact as the canonical uniform multi-algorithm
  view for the frozen `v0` pack.
- Leave future harness work to later cycles such as weighted portfolio views or
  candidate-wave reporting improvements.
