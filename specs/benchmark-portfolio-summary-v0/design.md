# Design -- benchmark-portfolio-summary-v0

## Summary

Now that the benchmark lane has three canonical reports on the same frozen pack
(`bfs`, `astar`, and `bidirectional-bfs`), pairwise markdown comparisons no
longer scale cleanly as the main portfolio view.

This spec adds a small portfolio-summary example that consumes two or more
existing benchmark-report JSON artifacts and renders one markdown summary with:

- overall scenario-win counts by algorithm
- family-level win counts by algorithm
- per-scenario winner rows with full ranking text

The change stays inside:

- `examples/`
- `artifacts/benchmark-reports/`

## Discovery Findings

- `examples/compare_benchmark_reports.rs` already proves that canonical report
  JSONs can be compared without changing the report schema.
- `C012` shows that the portfolio now has a real split winner state: `AStar`
  is still the overall leader while `BidirectionalBfs` is the first rooms-slice
  winner.
- The program doc explicitly asks which algorithm wins on which map family, but
  that answer is currently spread across multiple pairwise markdown artifacts.

## Proposed Shape

- Extract shared benchmark-report loading and comparability validation into a
  helper module under `examples/support/`.
- Keep `examples/compare_benchmark_reports.rs` but switch it to the shared
  helper so pairwise and portfolio summaries enforce the same validation rules.
- Add `examples/summarize_benchmark_portfolio.rs` that:
  - accepts an output markdown path followed by two or more report paths
  - validates report metadata and result consistency across the whole set
  - renders one markdown summary artifact
- Track the first canonical output at
  `artifacts/benchmark-reports/portfolio-summary-scenario-pack-v0-alpha.md`.

## Verification Plan

- `cargo test`
- `cargo check --benches --examples`
- `cargo run --example summarize_benchmark_portfolio -- artifacts/benchmark-reports/portfolio-summary-scenario-pack-v0-alpha.md artifacts/benchmark-reports/bfs-scenario-pack-v0-alpha.json artifacts/benchmark-reports/astar-scenario-pack-v0-alpha.json artifacts/benchmark-reports/bidirectional-bfs-scenario-pack-v0-alpha.json`
- `cargo fmt --all`
- `cargo clippy --all-targets --all-features -- -D warnings`
