# Tasks -- jump-point-search-v0

Meta:
- Spec: jump-point-search-v0 -- specialized uniform-cost grid search
- Depends on: `correctness-fixture-pack-v0`, `algorithm-comparison-benchmark-v0`, `path-validation-helpers-v0`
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

- [ ] T001: implement `JumpPointSearch` for the current uniform-cost 4-way grid and export it through the public crate surface (owner: unassigned) (scope: `src/`) (depends: -)
  - Covers: R001, R002, R003, R004, R005
  - Context: the current portfolio already covers plain heuristic search and plain bidirectional expansion, so the next bounded packet should test grid-specialized pruning on the same public contract.
  - Reuse_targets: `src/algorithms/astar.rs`; `src/algorithms/bfs.rs`; `src/search.rs`; `src/grid.rs`
  - Autonomy: high
  - Risk: high
  - Complexity: high
  - Bundle_with: T002
  - Verification_mode: mayor
  - DoD: `JumpPointSearch` is implemented, exported, reconstructs a full cardinal path, and returns correct `SearchResult` values under the existing public contract.
  - Validation: `cargo test`; `cargo check --benches`; `cargo fmt --all`; `cargo clippy --all-targets --all-features -- -D warnings`
  - Escalate if: the implementation cannot preserve correctness without narrowing the packet to a corridor-skipping variant.

- [ ] T002: extend the shared correctness fixture pack so `JumpPointSearch` is validated against the current deterministic starter cases (owner: unassigned) (scope: `tests/`) (depends: T001)
  - Covers: R001, R003, R004, R007
  - Context: alternate algorithms should keep landing behind the same shared correctness gate instead of adding algorithm-specific smoke tests only.
  - Reuse_targets: `tests/correctness_fixture_pack_v0.rs`; `tests/support/mod.rs`
  - Autonomy: high
  - Risk: low
  - Complexity: medium
  - Verification_mode: mayor
  - DoD: the shared correctness pack executes against `JumpPointSearch` without weakening existing assertions.
  - Validation: `cargo test`; `cargo fmt --all`; `cargo clippy --all-targets --all-features -- -D warnings`
  - Escalate if: the current fixtures reveal missing reconstruction semantics that belong in a separate correctness packet.

- [ ] T003: extend the baseline benchmark/report flow to capture `jump-point-search` on the frozen `v0` scenario pack (owner: unassigned) (scope: `benches/`, `examples/`) (depends: T001)
  - Covers: R006, R007
  - Context: this packet only creates reusable signal if the new algorithm can enter the same comparison lane as the kept BFS, A*, and bidirectional-BFS baselines.
  - Reuse_targets: `benches/baseline.rs`; `examples/capture_benchmark_report.rs`; `examples/compare_benchmark_reports.rs`
  - Autonomy: high
  - Risk: medium
  - Complexity: medium
  - Verification_mode: mayor
  - DoD: `cargo bench --bench baseline` and the report capture flow accept `jump-point-search` without changing the frozen scenario-pack schema.
  - Validation: `cargo check --benches`; `cargo bench --bench baseline`; `cargo run --example capture_benchmark_report -- jump-point-search artifacts/benchmark-reports/jump-point-search-scenario-pack-v0-alpha.json`; `cargo fmt --all`; `cargo clippy --all-targets --all-features -- -D warnings`
  - Escalate if: adding the algorithm requires a broader benchmark-harness redesign.
