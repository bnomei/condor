# Design -- benchmark-candidate-wave-reporting-v0

## Summary

The harness already has two stable reporting surfaces:

- `examples/compare_benchmark_reports.rs` for pairwise algorithm comparisons
- `examples/summarize_benchmark_portfolio.rs` for multi-algorithm portfolio
  views

What it does not have is a clean incumbent-versus-candidate surface for the
same algorithm on the same frozen pack. That gap is now real because the repo
preserves same-algorithm candidate report artifacts such as the weighted
`AStar` `C039` wave, but the existing shared validation path rejects duplicate
algorithm identities for portfolio use.

This packet adds a narrow candidate-wave example without changing the report
schema:

- shared support exposes pack/result comparability validation independently of
  algorithm uniqueness
- portfolio reporting keeps its distinct-algorithm rule
- a new candidate-wave example renders baseline/candidate labels for two
  reports with the same `algorithm`

The change stays inside:

- `examples/`
- `tests/`
- `artifacts/benchmark-reports/`

## Discovery Findings

- `examples/support/benchmark_report_support.rs` already contains the right
  metadata and correctness-consistency checks; the current limitation is that
  `validate_portfolio` also enforces unique algorithm names.
- `examples/compare_benchmark_reports.rs` is intentionally pairwise and
  algorithm-centric, which makes it a poor fit for same-algorithm candidate
  waves.
- The preserved `C039` weighted `AStar` candidate report already provides a
  concrete same-algorithm wave that can seed the first canonical artifact
  without changing the benchmark harness or regenerating candidate data.

## Proposed Shape

- Extract a public `validate_comparable_reports` helper from
  `examples/support/benchmark_report_support.rs` that validates pack metadata,
  scenario shape, and path-result consistency for any two reports.
- Keep `validate_portfolio` as the portfolio-only wrapper that additionally
  rejects duplicate algorithm identities.
- Add `examples/compare_candidate_benchmark_reports.rs` that:
  - accepts baseline report path, candidate report path, baseline label,
    candidate label, and output markdown path
  - requires identical `algorithm` values
  - uses `validate_comparable_reports`
  - renders a markdown artifact framed around baseline versus candidate rather
    than left algorithm versus right algorithm
- Track the first canonical output at
  `artifacts/benchmark-reports/astar-weighted-benchmark-pack-v0-alpha-vs-c039-candidate.md`.

## Verification Plan

- `cargo test`
- `cargo check --benches --examples`
- `cargo run --example compare_candidate_benchmark_reports -- artifacts/benchmark-reports/astar-weighted-benchmark-pack-v0-alpha.json artifacts/benchmark-reports/astar-weighted-benchmark-pack-v0-c039.json alpha c039-cost-first artifacts/benchmark-reports/astar-weighted-benchmark-pack-v0-alpha-vs-c039-candidate.md`
- `cargo fmt --all`
- `cargo clippy --all-targets --all-features -- -D warnings`
