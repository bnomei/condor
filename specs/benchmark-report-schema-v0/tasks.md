# Tasks -- benchmark-report-schema-v0

Meta:
- Spec: benchmark-report-schema-v0 -- stable benchmark report capture
- Depends on: `scenario-pack-manifest-v0`
- Global scope:
  - `Cargo.toml`
  - `benches/`
  - `examples/`
  - `artifacts/benchmark-reports/`

## In Progress

- (none)

## Blocked

- (none)

## Todo

- (none)

## Done

- [x] T001: extract shared benchmark scenario-pack support and define the report-side Criterion estimate loader needed for canonical capture (owner: mayor) (scope: `Cargo.toml`, `benches/`) (depends: -)
  - Covers: R001, R003, R005, R006
  - Context: the current manifest-backed bench proves the pack works, but all scenario-building logic still lives inline in `benches/baseline.rs`. The report capture tool needs the same deterministic scenario construction and benchmark-id mapping without duplicating logic.
  - Reuse_targets: `benches/baseline.rs`; `fixtures/benchmark_scenario_pack_v0.toml`; `docs/benchmark-harness-v0.md`
  - Autonomy: high
  - Risk: medium
  - Complexity: medium
  - Bundle_with: T002
  - Verification_mode: mayor
  - Verification_status: passed
  - DoD: the benchmark harness uses shared support code and the report-capture path can load Criterion estimate data for every manifest-backed scenario.
  - Validation: `cargo test`; `cargo check --benches`; `cargo bench --bench baseline`; `cargo run --example capture_benchmark_report -- artifacts/benchmark-reports/bfs-scenario-pack-v0-alpha.json`; `cargo fmt --all`; `cargo clippy --all-targets --all-features -- -D warnings`
  - Escalate if: sharing the scenario-pack logic requires broad library API changes instead of benchmark-tooling-only changes.

- [x] T002: add the benchmark report capture command and generate the first repo-tracked BFS report artifact for `scenario-pack-v0-alpha` (owner: mayor) (scope: `examples/`, `artifacts/benchmark-reports/`) (depends: T001)
  - Covers: R001, R002, R004, R005, R006, R007
  - Context: `loops/pathfinding-algorithm-bakeoff/artifacts/C002-bfs-baseline-v0.md` is the current durable timing artifact, but it is markdown-only and omits machine-readable search metrics. This task should generate the first canonical JSON report for the same wave.
  - Reuse_targets: `fixtures/benchmark_scenario_pack_v0.toml`; `loops/pathfinding-algorithm-bakeoff/artifacts/C002-bfs-baseline-v0.md`; `docs/benchmark-harness-v0.md`
  - Autonomy: high
  - Risk: medium
  - Complexity: medium
  - Verification_mode: mayor
  - Verification_status: passed
  - DoD: `cargo run --example capture_benchmark_report -- artifacts/benchmark-reports/bfs-scenario-pack-v0-alpha.json` writes a complete JSON report for every manifest-backed scenario with stable search and timing fields.
  - Validation: `cargo test`; `cargo check --benches`; `cargo bench --bench baseline`; `cargo run --example capture_benchmark_report -- artifacts/benchmark-reports/bfs-scenario-pack-v0-alpha.json`; `cargo fmt --all`; `cargo clippy --all-targets --all-features -- -D warnings`
  - Escalate if: canonical report generation depends on unstable parsing of Criterion output beyond the known estimate files.
