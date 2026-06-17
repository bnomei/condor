# Tasks -- algorithm-comparison-benchmark-v0

Meta:
- Spec: algorithm-comparison-benchmark-v0 -- benchmark BFS and A* under one frozen flow
- Depends on: `benchmark-report-schema-v0`, `astar-v0`
- Global scope:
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

- [x] T001: generalize the scenario-pack benchmark ids and baseline bench so `Bfs` and `AStar` both run across the frozen `v0` pack (owner: mayor) (scope: `benches/`) (depends: -)
  - Covers: R001, R002, R004
  - Context: the current benchmark lane is still single-algorithm even though A* is now implemented and validated.
  - Reuse_targets: `benches/baseline.rs`; `benches/scenario_pack.rs`; `src/algorithms/astar.rs`
  - Autonomy: high
  - Risk: medium
  - Complexity: medium
  - Bundle_with: T002
  - Verification_mode: mayor
  - Verification_status: passed
  - DoD: `cargo bench --bench baseline` emits Criterion results for both `bfs/...` and `astar/...` targets under the current scenario pack.
  - Validation: `cargo test`; `cargo check --benches`; `cargo bench --bench baseline`; `cargo run --example capture_benchmark_report -- bfs artifacts/benchmark-reports/bfs-scenario-pack-v0-alpha.json`; `cargo run --example capture_benchmark_report -- astar artifacts/benchmark-reports/astar-scenario-pack-v0-alpha.json`; `cargo fmt --all`; `cargo clippy --all-targets --all-features -- -D warnings`
  - Escalate if: supporting multiple algorithms requires widening the scenario-pack schema or public library API.

- [x] T002: parameterize canonical report capture by algorithm and generate the first A* report artifact alongside the refreshed BFS artifact (owner: mayor) (scope: `examples/`, `artifacts/benchmark-reports/`) (depends: T001)
  - Covers: R002, R003, R004, R005
  - Context: the report schema is already stable; this task should extend the current capture flow instead of inventing a new one.
  - Reuse_targets: `examples/capture_benchmark_report.rs`; `artifacts/benchmark-reports/bfs-scenario-pack-v0-alpha.json`
  - Autonomy: high
  - Risk: medium
  - Complexity: medium
  - Verification_mode: mayor
  - Verification_status: passed
  - DoD: the capture tool can emit canonical reports for both `bfs` and `astar`, and `artifacts/benchmark-reports/astar-scenario-pack-v0-alpha.json` exists.
  - Validation: `cargo test`; `cargo check --benches`; `cargo bench --bench baseline`; `cargo run --example capture_benchmark_report -- bfs artifacts/benchmark-reports/bfs-scenario-pack-v0-alpha.json`; `cargo run --example capture_benchmark_report -- astar artifacts/benchmark-reports/astar-scenario-pack-v0-alpha.json`; `cargo fmt --all`; `cargo clippy --all-targets --all-features -- -D warnings`
  - Escalate if: the comparison flow needs a new report schema instead of the existing one.
