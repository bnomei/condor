# Tasks -- scenario-pack-manifest-v0

Meta:
- Spec: scenario-pack-manifest-v0 -- first benchmark scenario pack manifest
- Depends on: none
- Global scope:
  - `Cargo.toml`
  - `benches/`
  - `fixtures/`

## In Progress

- (none)

## Blocked

- (none)

## Todo

- (none)

## Done

- [x] T001: add the `v0` scenario-pack manifest with deterministic scenario entries across the required starter families (owner: mayor) (scope: `fixtures/`) (depends: -)
  - Covers: R001, R002, R003, R005, R006
  - Context: `docs/map-corpus-v0.md` and `docs/benchmark-harness-v0.md` already define the target families and benchmark-policy expectations. The manifest should be authoritative for the benchmark pack rather than keeping scenario selection implicit in bench code.
  - Reuse_targets: `docs/map-corpus-v0.md`; `docs/benchmark-harness-v0.md`
  - Autonomy: high
  - Risk: low
  - Complexity: medium
  - Bundle_with: T002
  - Verification_mode: mayor
  - Verification_status: passed
  - DoD: `fixtures/benchmark_scenario_pack_v0.toml` exists and declares deterministic scenarios spanning the required `v0` families.
  - Validation: `cargo check --benches`; `cargo bench --bench baseline`; `cargo fmt --all`; `cargo clippy --all-targets --all-features -- -D warnings`
  - Escalate if: the manifest cannot express the required deterministic parameters without broadening scope into library changes.

- [x] T002: update the Criterion baseline bench to load the manifest, construct deterministic scenarios, and benchmark each scenario by id through the public API (owner: mayor) (scope: `Cargo.toml`, `benches/`) (depends: T001)
  - Covers: R003, R004, R005, R006
  - Context: the current baseline bench is a single hardcoded choke-point case. This task should replace that hardcoded setup with manifest-backed scenarios while preserving the existing bootstrap case as one scenario entry.
  - Reuse_targets: `benches/baseline.rs`; `src/search.rs`
  - Autonomy: high
  - Risk: medium
  - Complexity: medium
  - Verification_mode: mayor
  - Verification_status: passed
  - DoD: `cargo bench --bench baseline` benchmarks all manifest-backed scenarios using stable scenario-id keyed names through the public API.
  - Validation: `cargo check --benches`; `cargo bench --bench baseline`; `cargo fmt --all`; `cargo clippy --all-targets --all-features -- -D warnings`
  - Escalate if: manifest loading requires non-benchmark code changes or unstable parser behavior.
