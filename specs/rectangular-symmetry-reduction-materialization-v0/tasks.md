# Tasks -- rectangular-symmetry-reduction-materialization-v0

Meta:
- Spec: rectangular-symmetry-reduction-materialization-v0 -- materialized reduced-room graph for RSR
- Depends on: `rectangular-symmetry-reduction-v0`, `algorithm-comparison-benchmark-v0`, `path-validation-helpers-v0`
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

- [ ] T001: materialize the room decomposition and reduced-room connectivity once per RSR query so successor expansion can reuse precomputed room structure instead of rediscovering geometry on every pop (owner: unassigned) (scope: `src/`) (depends: -)
  - Covers: R001, R002, R003, R004, R005
  - Context: `C015` and `C016` showed that the search shape is good but the implementation still pays too much for repeated room-structure work inside expansion; `C017` reverted an eager whole-graph materialization attempt, `C019` reverted a broader decomposition-side cache attempt, `C020` plus `C021` reverted emitter-level direct-index rewrites, `C022` reverted touched-room side caches, and `C023` kept only the inserted-endpoint adapter subset, so this task must stay smaller than the failed room-side materialization packets.
  - Reuse_targets: `src/algorithms/rectangular_symmetry_reduction.rs`; `src/algorithms/astar.rs`; `src/search.rs`; `src/grid.rs`
  - Autonomy: high
  - Risk: high
  - Complexity: high
  - Bundle_with: T002
  - Verification_mode: mayor
  - DoD: any remaining RSR materialized view builds on the kept inserted-endpoint adapter baseline, preserves exact path reconstruction, does not widen the public API, and avoids eager whole-graph precompute, broader decomposition-side caches, emitter-only direct-index rewrites, and the touched-room side-cache shape rejected in `C022`.
  - Validation: `cargo test`; `cargo check --benches`; `cargo fmt --all`; `cargo clippy --all-targets --all-features -- -D warnings`
  - Escalate if: the implementation needs a persistent cross-query cache, a new public preprocessing API, a stats-contract change, or can only perform well with eager whole-graph materialization or broader decomposition-side precompute.

- [ ] T002: extend regression coverage so the materialized RSR path keeps passing the shared correctness fixture pack and any focused algorithm tests needed for room-structure edge cases (owner: unassigned) (scope: `tests/`, `src/`) (depends: T001)
  - Covers: R003, R004, R005, R006
  - Context: the search-shape work is only usable if the same exact-path and no-path assertions stay intact under the materialized representation.
  - Reuse_targets: `tests/correctness_fixture_pack_v0.rs`; `tests/support/mod.rs`; `src/algorithms/rectangular_symmetry_reduction.rs`
  - Autonomy: high
  - Risk: medium
  - Complexity: medium
  - Verification_mode: mayor
  - DoD: the shared correctness pack still passes for `RectangularSymmetryReduction`, and any new focused regression tests cover the materialized room-graph path where needed.
  - Validation: `cargo test`; `cargo fmt --all`; `cargo clippy --all-targets --all-features -- -D warnings`
  - Escalate if: the materialized representation changes visited-node semantics enough to require a separate loop decision before this spec can close.

- [ ] T003: refresh the canonical RSR benchmark/report artifacts on the frozen `v0` pack so the bakeoff loop can run the next keep/revert cycle against the materialized implementation (owner: unassigned) (scope: `benches/`, `examples/`, `artifacts/benchmark-reports/`) (depends: T001)
  - Covers: R006, R007
  - Context: this packet only adds durable signal if the materialized implementation lands behind the same report-capture flow already used for BFS, A*, bidirectional BFS, and the current RSR baseline.
  - Reuse_targets: `benches/baseline.rs`; `examples/capture_benchmark_report.rs`; `examples/compare_benchmark_reports.rs`; `artifacts/benchmark-reports/rectangular-symmetry-reduction-scenario-pack-v0-alpha.json`
  - Autonomy: high
  - Risk: medium
  - Complexity: medium
  - Verification_mode: mayor
  - DoD: the refreshed RSR implementation is benchmarked and captured through the existing scenario-pack/report flow without schema changes, leaving the bakeoff loop with current artifacts for the next comparison cycle.
  - Validation: `cargo check --benches`; `cargo bench --bench baseline`; `cargo run --example capture_benchmark_report -- rectangular-symmetry-reduction artifacts/benchmark-reports/rectangular-symmetry-reduction-scenario-pack-v0-alpha.json`; `cargo fmt --all`; `cargo clippy --all-targets --all-features -- -D warnings`
  - Escalate if: the materialized implementation requires a broader benchmark-harness redesign or a report-schema change.

## Done

- (none)
