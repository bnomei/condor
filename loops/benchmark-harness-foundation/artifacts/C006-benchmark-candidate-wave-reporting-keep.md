# C006 Benchmark Candidate-Wave Reporting Keep

Captured for `benchmark-harness-foundation/C006`.

## Hypothesis

If the harness already has canonical pairwise and portfolio reporting, but the
repo preserves same-algorithm candidate reports from tuning waves, then the
next harness packet should add a narrow candidate-wave surface rather than
another summary artifact or a schema change.

## Validation

- `cargo test`
- `cargo check --benches --examples`
- `cargo run --example compare_candidate_benchmark_reports -- artifacts/benchmark-reports/astar-weighted-benchmark-pack-v0-alpha.json artifacts/benchmark-reports/astar-weighted-benchmark-pack-v0-c039.json alpha c039-cost-first artifacts/benchmark-reports/astar-weighted-benchmark-pack-v0-alpha-vs-c039-candidate.md`
- `cargo fmt --all`
- `cargo clippy --all-targets --all-features -- -D warnings`

## Results

Implemented surfaces:

- shared comparable-report validation in
  `examples/support/benchmark_report_support.rs`
- same-algorithm candidate-wave reporting example in
  `examples/compare_candidate_benchmark_reports.rs`
- deterministic validation in
  `tests/benchmark_candidate_wave_reporting_v0.rs`

New canonical artifact:

- `artifacts/benchmark-reports/astar-weighted-benchmark-pack-v0-alpha-vs-c039-candidate.md`

Artifact summary:

- `c039-cost-first` faster on `2/6` scenarios
- `alpha` faster on `4/6` scenarios
- path-result consistency confirmed on `6/6` scenarios

The new surface closes the missing incumbent-versus-candidate gap without
changing the JSON report schema or disturbing the existing pairwise and
portfolio flows.

## Decision

- Keep and close `benchmark-candidate-wave-reporting-v0`.
- Treat the weighted `AStar` alpha-versus-`C039` artifact as the canonical
  same-algorithm candidate-wave baseline.
- Leave future harness work idle until candidate-wave use reveals another real
  reporting bottleneck.
