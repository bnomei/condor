# Tasks -- jump-point-search-cardinal-pruning-v0

Meta:
- Spec: jump-point-search-cardinal-pruning-v0 -- narrowed 4-way JPS packet
- Depends on: `correctness-fixture-pack-v0`, `algorithm-comparison-benchmark-v0`, `path-validation-helpers-v0`
- Global scope:
  - `src/`
  - `tests/`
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

- [x] T001: implement `JumpPointSearch` as a bounded 4-way cardinal-pruning search and export it through the public crate surface (owner: mayor) (scope: `src/`) (depends: -)
  - Covers: R001, R002, R003, R004, R005
  - Context: `C024` re-opened the JPS family after `C023` because it adds more new signal than more RSR micro-optimization or a bidirectional heuristic recombination, but the packet must stay narrower than the old broad `jump-point-search-v0` ambition.
  - Reuse_targets: `src/algorithms/astar.rs`; `src/algorithms/rectangular_symmetry_reduction.rs`; `src/search.rs`; `src/grid.rs`
  - Autonomy: high
  - Risk: high
  - Complexity: high
  - Bundle_with: T002
  - Verification_mode: mayor
  - Verification_status: passed
  - DoD: `JumpPointSearch` is implemented, exported, reconstructs a full cardinal path, and preserves the existing `SearchResult` contract under the current 4-way uniform-cost model.
  - Validation: `cargo test`; `cargo check --benches`; `cargo fmt --all`; `cargo clippy --all-targets --all-features -- -D warnings`
  - Escalate if: preserving correctness requires preprocessing, a public API change, or widening the packet beyond bounded 4-way cardinal pruning.

- [x] T002: extend the shared correctness fixture pack so `JumpPointSearch` is validated against the deterministic starter cases and any focused regressions needed for corridor-skipping semantics (owner: mayor) (scope: `tests/`, `src/`) (depends: T001)
  - Covers: R001, R003, R004, R007
  - Context: alternate algorithms should keep landing behind the same correctness gate instead of growing isolated smoke tests only.
  - Reuse_targets: `tests/correctness_fixture_pack_v0.rs`; `tests/support/mod.rs`; `src/algorithms/rectangular_symmetry_reduction.rs`
  - Autonomy: high
  - Risk: medium
  - Complexity: medium
  - Verification_mode: mayor
  - Verification_status: passed
  - DoD: the shared correctness pack executes against `JumpPointSearch` without weakening existing assertions, and any new focused regressions cover the bounded cardinal-pruning behavior where needed.
  - Validation: `cargo test`; `cargo fmt --all`; `cargo clippy --all-targets --all-features -- -D warnings`
  - Escalate if: the current fixture pack reveals a reconstruction-contract gap that belongs in a separate correctness packet.

- [x] T003: extend the baseline benchmark/report flow to capture `jump-point-search` on the frozen `v0` scenario pack (owner: mayor) (scope: `benches/`, `examples/`, `artifacts/benchmark-reports/`) (depends: T001)
  - Covers: R006, R007
  - Context: this packet only creates reusable signal if the new algorithm can enter the same comparison lane as the kept BFS, A*, bidirectional-BFS, and RSR baselines.
  - Reuse_targets: `benches/baseline.rs`; `examples/capture_benchmark_report.rs`; `examples/compare_benchmark_reports.rs`; `artifacts/benchmark-reports/`
  - Autonomy: high
  - Risk: medium
  - Complexity: medium
  - Verification_mode: mayor
  - Verification_status: passed
  - DoD: `cargo bench --bench baseline` and the report-capture flow accept `jump-point-search` without changing the frozen scenario-pack schema or report format.
  - Validation: `cargo check --benches`; `cargo bench --bench baseline`; `cargo run --example capture_benchmark_report -- jump-point-search artifacts/benchmark-reports/jump-point-search-scenario-pack-v0-alpha.json`; `cargo fmt --all`; `cargo clippy --all-targets --all-features -- -D warnings`
  - Escalate if: adding the algorithm requires a broader benchmark-harness redesign.
