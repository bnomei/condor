# Tasks -- bidirectional-bfs-v0

Meta:
- Spec: bidirectional-bfs-v0 -- bidirectional shortest-path baseline
- Depends on: `correctness-fixture-pack-v0`, `algorithm-comparison-benchmark-v0`
- Global scope:
  - `src/`
  - `tests/`
  - `benches/`
  - `examples/`

## In Progress

- (none)

## Blocked

- (none)

## Todo

- (none)

## Done

- [x] T001: implement `BidirectionalBfs` for the current uniform-cost 4-way grid and export it through the public crate surface (owner: mayor) (scope: `src/`) (depends: -)
  - Covers: R001, R002, R003, R004, R005
  - Context: `C011` shows a rooms slice where Manhattan-guided A* is badly misaligned, so the next bounded move is a non-heuristic alternate search family on the same public contract.
  - Reuse_targets: `src/algorithms/bfs.rs`; `src/algorithms/astar.rs`; `src/search.rs`; `src/grid.rs`
  - Autonomy: high
  - Risk: medium
  - Complexity: medium
  - Bundle_with: T002
  - Verification_mode: mayor
  - Verification_status: passed
  - DoD: `BidirectionalBfs` returns correct `SearchResult` values under the current public contract and is exported from the crate.
  - Validation: `cargo test`; `cargo check --benches`; `cargo fmt --all`; `cargo clippy --all-targets --all-features -- -D warnings`
  - Escalate if: the implementation needs a new public stats contract or a scenario-pack format change.

- [x] T002: extend the shared correctness fixture pack so `BidirectionalBfs` is validated against the current deterministic starter cases (owner: mayor) (scope: `tests/`) (depends: T001)
  - Covers: R001, R002, R004, R007
  - Context: alternate algorithms should land behind the same starter correctness gate as `Bfs` and `AStar`.
  - Reuse_targets: `tests/correctness_fixture_pack_v0.rs`; `src/algorithms/bfs.rs`; `src/algorithms/astar.rs`
  - Autonomy: high
  - Risk: low
  - Complexity: medium
  - Verification_mode: mayor
  - Verification_status: passed
  - DoD: the shared correctness pack executes against `BidirectionalBfs` without weakening existing assertions.
  - Validation: `cargo test`; `cargo fmt --all`; `cargo clippy --all-targets --all-features -- -D warnings`
  - Escalate if: the current fixture pack turns out to encode single-frontier assumptions that need a helper packet first.

- [x] T003: extend the baseline benchmark/report flow to capture `bidirectional-bfs` on the frozen `v0` scenario pack (owner: mayor) (scope: `benches/`, `examples/`) (depends: T001)
  - Covers: R006, R007
  - Context: the algorithm packet is only useful if it can enter the same comparison lane as the kept BFS and A* baselines.
  - Reuse_targets: `benches/baseline.rs`; `examples/capture_benchmark_report.rs`; `examples/compare_benchmark_reports.rs`
  - Autonomy: high
  - Risk: medium
  - Complexity: medium
  - Verification_mode: mayor
  - Verification_status: passed
  - DoD: `cargo bench --bench baseline` and the report capture flow accept `bidirectional-bfs` without changing the scenario-pack schema.
  - Validation: `cargo check --benches`; `cargo bench --bench baseline`; `cargo run --example capture_benchmark_report -- bidirectional-bfs artifacts/benchmark-reports/bidirectional-bfs-scenario-pack-v0-alpha.json`; `cargo fmt --all`; `cargo clippy --all-targets --all-features -- -D warnings`
  - Escalate if: adding the algorithm requires a new report schema or a broader benchmark-harness redesign.
