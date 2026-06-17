# Tasks -- astar-v0

Meta:
- Spec: astar-v0 -- first alternate shortest-path algorithm
- Depends on: `correctness-fixture-pack-v0`, `benchmark-report-schema-v0`
- Global scope:
  - `src/`
  - `tests/`

## In Progress

- (none)

## Blocked

- (none)

## Todo

- (none)

## Done

- [x] T001: implement `AStar` for the current uniform-cost 4-way grid and export it through the public crate surface (owner: mayor) (scope: `src/`) (depends: -)
  - Covers: R001, R002, R003, R004
  - Context: BFS is the current baseline, and the next clean algorithm step is a heuristic search that still preserves shortest-path correctness on the same movement model.
  - Reuse_targets: `src/algorithms/bfs.rs`; `src/search.rs`; `src/grid.rs`
  - Autonomy: high
  - Risk: medium
  - Complexity: medium
  - Bundle_with: T002
  - Verification_mode: mayor
  - Verification_status: passed
  - DoD: `AStar` is implemented, exported, and returns correct `SearchResult` values under the existing public contract.
  - Validation: `cargo test`; `cargo check --benches`; `cargo run --example capture_benchmark_report -- artifacts/benchmark-reports/bfs-scenario-pack-v0-alpha.json`; `cargo fmt --all`; `cargo clippy --all-targets --all-features -- -D warnings`
  - Escalate if: the implementation needs weighted costs, diagonal movement, or public API changes outside the current search contract.

- [x] T002: extend the starter correctness fixture pack so `AStar` is proven against the same deterministic cases as `Bfs` (owner: mayor) (scope: `tests/`) (depends: T001)
  - Covers: R001, R005
  - Context: the first alternate algorithm should not land behind weaker tests than the BFS baseline already uses.
  - Reuse_targets: `tests/correctness_fixture_pack_v0.rs`; `src/algorithms/bfs.rs`
  - Autonomy: high
  - Risk: low
  - Complexity: medium
  - Verification_mode: mayor
  - Verification_status: passed
  - DoD: the existing correctness fixtures execute against both `Bfs` and `AStar` without weakening the current assertions.
  - Validation: `cargo test`; `cargo check --benches`; `cargo run --example capture_benchmark_report -- artifacts/benchmark-reports/bfs-scenario-pack-v0-alpha.json`; `cargo fmt --all`; `cargo clippy --all-targets --all-features -- -D warnings`
  - Escalate if: the current fixture pack is too BFS-specific and requires a separate correctness-helper packet before it can support a second algorithm.
