# Design -- benchmark-report-schema-v0

## Summary

Freeze the first durable benchmark artifact format by introducing a shared
scenario-pack support module for benchmark tooling and a capture example that
merges:

- scenario metadata from `fixtures/benchmark_scenario_pack_v0.toml`
- search metrics computed through the public API
- timing metrics from Criterion estimate files in `target/criterion/`

The implementation should stay inside benchmark tooling surfaces:

- `Cargo.toml`
- `benches/`
- `examples/`
- `artifacts/benchmark-reports/`

It should not change algorithm semantics or broaden the public library API.

## Discovery Findings

- `docs/benchmark-harness-v0.md` already freezes the required metadata fields
  and reset rules for canonical benchmark captures.
- `fixtures/benchmark_scenario_pack_v0.toml` is now the authoritative `v0`
  scenario pack and already carries the stable scenario metadata this report
  needs.
- `benches/baseline.rs` currently owns manifest parsing and deterministic
  scenario construction inline, which prevents reuse by any report-capture
  tool.
- `loops/pathfinding-algorithm-bakeoff/artifacts/C002-bfs-baseline-v0.md`
  proves the current timing wave exists, but it is markdown-only and does not
  yet persist search metrics or a machine-readable schema.
- Criterion already writes per-benchmark estimate files under
  `target/criterion/<sanitized-benchmark-id>/new/estimates.json`; the report
  capture tool can treat those files as the timing source of truth.

## Proposed Shape

- Extract the scenario-pack parsing and deterministic grid builders from
  `benches/baseline.rs` into `benches/scenario_pack.rs`.
- Keep the Criterion bench thin: it should load scenarios from the shared
  support module and benchmark them exactly as before.
- Add `examples/capture_benchmark_report.rs` that:
  - loads the same `v0` scenario pack through the shared support module
  - runs BFS once per scenario through the public API to capture search stats
  - loads the matching Criterion estimate file for each benchmark id
  - writes one pretty-printed JSON report to a requested output path
- Track the first generated report under
  `artifacts/benchmark-reports/bfs-scenario-pack-v0-alpha.json`.

## Report Model

The JSON report should contain:

- top-level metadata:
  - `format_version`
  - `benchmark_command`
  - `algorithm`
  - `pack_id`
  - `captured_at_epoch_seconds`
- per-scenario entries:
  - `benchmark_id`
  - `scenario_id`
  - `family`
  - `slice`
  - `width`
  - `height`
  - `movement_model`
  - `cost_model`
  - `result_found`
  - `path_cost`
  - `visited_nodes`
  - `timing_ns`:
    - `slope_point_estimate`
    - `slope_confidence_lower`
    - `slope_confidence_upper`
    - `median_point_estimate`

Epoch seconds are sufficient for `v0` and avoid bringing timestamp-formatting
dependencies into the benchmark tooling.

## Failure Policy

- Missing or unreadable manifest files should fail immediately.
- Missing Criterion estimate files should fail immediately.
- A mismatch between the scenario pack and the expected Criterion benchmark id
  should fail immediately.
- The generated canonical report should never omit a scenario silently.

## Verification Plan

- `cargo test`
- `cargo check --benches`
- `cargo bench --bench baseline`
- `cargo run --example capture_benchmark_report -- artifacts/benchmark-reports/bfs-scenario-pack-v0-alpha.json`
- `cargo fmt --all`
- `cargo clippy --all-targets --all-features -- -D warnings`
