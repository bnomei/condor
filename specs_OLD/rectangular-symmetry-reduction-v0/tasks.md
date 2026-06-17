# Tasks -- rectangular-symmetry-reduction-v0

Meta:
- Spec: rectangular-symmetry-reduction-v0 -- 4-connected symmetry-reduction search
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

- (none)

## Done

- [x] T001: implement `RectangularSymmetryReduction` for the current uniform-cost 4-way grid and export it through the public crate surface (owner: mayor) (scope: `src/`) (depends: -)
  - Covers: R001, R002, R003, R004, R005, R006
  - Context: the current portfolio has exhausted low-signal A* tie-break experiments and plain bidirectional widening; the next bounded move is a true 4-connected symmetry-reduction candidate for room-heavy maps.
  - Reuse_targets: `src/algorithms/astar.rs`; `src/algorithms/bfs.rs`; `src/algorithms/bidirectional_bfs.rs`; `src/search.rs`; `src/grid.rs`
  - Autonomy: high
  - Risk: high
  - Complexity: high
  - Bundle_with: T002
  - Verification_mode: mayor
  - Verification_status: passed
  - DoD: `RectangularSymmetryReduction` is implemented, exported, reconstructs a full cardinal path, and returns correct `SearchResult` values under the existing public contract.
  - Validation: `cargo test`; `cargo check --benches`; `cargo fmt --all`; `cargo clippy --all-targets --all-features -- -D warnings`
  - Escalate if: the implementation needs a persistent grid cache, a broader map-decomposition layer, or a new public stats contract.

- [x] T002: extend the shared correctness fixture pack so `RectangularSymmetryReduction` is validated against the current deterministic starter cases (owner: mayor) (scope: `tests/`) (depends: T001)
  - Covers: R001, R004, R007
  - Context: alternate algorithms should keep landing behind the same shared correctness gate rather than adding one-off smoke tests.
  - Reuse_targets: `tests/correctness_fixture_pack_v0.rs`; `tests/support/mod.rs`
  - Autonomy: high
  - Risk: medium
  - Complexity: medium
  - Verification_mode: mayor
  - Verification_status: passed
  - DoD: the shared correctness pack executes against `RectangularSymmetryReduction` without weakening existing assertions.
  - Validation: `cargo test`; `cargo fmt --all`; `cargo clippy --all-targets --all-features -- -D warnings`
  - Escalate if: exact-path fixtures expose macro-edge reconstruction gaps that belong in a separate correctness packet.

- [x] T003: extend the baseline benchmark/report flow to capture `rectangular-symmetry-reduction` on the frozen `v0` scenario pack (owner: mayor) (scope: `benches/`, `examples/`) (depends: T001)
  - Covers: R008
  - Context: this packet only adds reusable signal if the new algorithm can enter the same comparison lane as the kept BFS, A*, and bidirectional-BFS baselines.
  - Reuse_targets: `benches/baseline.rs`; `examples/capture_benchmark_report.rs`; `examples/compare_benchmark_reports.rs`
  - Autonomy: high
  - Risk: medium
  - Complexity: medium
  - Verification_mode: mayor
  - Verification_status: passed
  - DoD: `cargo bench --bench baseline` and the report capture flow accept `rectangular-symmetry-reduction` without changing the frozen scenario-pack schema.
  - Validation: `cargo check --benches`; `cargo bench --bench baseline`; `cargo run --example capture_benchmark_report -- rectangular-symmetry-reduction artifacts/benchmark-reports/rectangular-symmetry-reduction-scenario-pack-v0-alpha.json`; `cargo fmt --all`; `cargo clippy --all-targets --all-features -- -D warnings`
  - Escalate if: adding the algorithm requires a broader benchmark-harness redesign.
