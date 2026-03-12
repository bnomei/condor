# C005 Weighted Portfolio Summary Keep

Captured for `benchmark-harness-foundation/C005`.

## Hypothesis

If the uniform lane now has a canonical multi-algorithm portfolio summary and
the weighted lane already has stable canonical `AStar` and `Dijkstra` reports
on one frozen pack, then the next harness refill should track the equivalent
weighted portfolio summary artifact instead of leaving weighted results in a
pairwise-only view.

## Validation

- inspect `loops/benchmark-harness-foundation/ledger.md`
- inspect `artifacts/benchmark-reports/portfolio-summary-scenario-pack-v0-alpha.md`
- inspect `artifacts/benchmark-reports/astar-vs-dijkstra-weighted-benchmark-pack-v0-alpha.md`
- inspect `examples/summarize_benchmark_portfolio.rs`
- `cargo run --example summarize_benchmark_portfolio -- artifacts/benchmark-reports/portfolio-summary-weighted-benchmark-pack-v0-alpha.md artifacts/benchmark-reports/astar-weighted-benchmark-pack-v0-alpha.json artifacts/benchmark-reports/dijkstra-weighted-benchmark-pack-v0-alpha.json`
- `cargo fmt --all`
- `cargo test`
- `cargo clippy --all-targets --all-features -- -D warnings`

## Results

The existing portfolio-summary tooling already supports the weighted lane
without code changes.

New canonical weighted summary:

- artifact:
  `artifacts/benchmark-reports/portfolio-summary-weighted-benchmark-pack-v0-alpha.md`
- overall standing:
  - `AStar` wins `4/6`
  - `Dijkstra` wins `2/6`
- family winners:
  - `AStar`: `structured-terrain`, `weighted-chokepoint`, `weighted-detour`,
    `weighted-ridge-bands`
  - `Dijkstra`: `weighted-heuristic-traps`, `weighted-warehouse-lanes`

The weighted lane now has a canonical portfolio view analogous to the uniform
summary, and the artifact preserves path-cost consistency on all six scenarios.

## Decision

- Keep the weighted portfolio summary artifact.
- Treat it as the canonical weighted portfolio baseline alongside the existing
  pairwise weighted comparison.
- Leave future harness work to candidate-wave reporting or later portfolio
  generalization rather than another immediate summary-surface change.
