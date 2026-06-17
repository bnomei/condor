# Tasks -- anya-v0

Meta:
- Spec: anya-v0 -- next descendant on the shared any-angle grid lane
- Depends on: `any-angle-grid-foundation-v0`, `lazy-theta-star-v0`
- Global scope:
  - `artifacts/benchmark-reports/`
  - `benches/`
  - `docs/`
  - `examples/`
  - `specs/`
  - `src/`
  - `tests/`

## In Progress

- (none)

## Blocked

- (none)

## Todo

- (none)

## Done

- [x] T002: extend deterministic any-angle coverage so `ThetaStar`,
  `LazyThetaStar`, and `Anya` are judged on the same repo-tracked scenarios
  and expected outcomes (owner: worker:019cf268-deca-7f73-b490-847ffc57385f)
  (scope: `tests/`) (depends: T001)
  - Covers: R002, R003, R005
  - Verification_mode: worker
  - DoD:
    - the existing any-angle scenario pack is reused without a fixture-format
      change
    - shared tests assert geometric legality, exact-cost, and no-path behavior
      for `Anya`
    - the current `ThetaStar` and `LazyThetaStar` coverage stays green on the
      same scenarios
  - Validation:
    - `cargo test --test anya_v0`
  - Reuse_targets:
    - `fixtures/any_angle_benchmark_pack_v0.toml`
    - `tests/lazy_theta_star_v0.rs`
    - `tests/any_angle_benchmark_capture_v0.rs`
    - `tests/support/mod.rs`
  - Escalate_if:
    - the current any-angle scenarios are too narrow to distinguish `Anya`
      honestly without a fixture-widening packet first

- [x] T003: generalize the any-angle benchmark/report surface so it can emit a
  canonical `Anya` artifact without changing the current report schema, then
  document the remaining deferred descendants
  (owner: worker:019cf268-deca-7f73-b490-847ffc57385f)
  (scope: `artifacts/benchmark-reports/`, `benches/`, `docs/`, `examples/`,
  `specs/`) (depends: T001, T002)
  - Covers: R003, R004, R005, R006
  - Verification_mode: worker
  - DoD:
    - the any-angle benchmark lane can run `ThetaStar`, `LazyThetaStar`, and
      `Anya`
    - a canonical `Anya` artifact exists beside the current any-angle
      artifacts
    - docs keep `field-d-star-v0` and broader pragmatic-navmesh rebundling
      explicitly deferred
  - Validation:
    - `cargo test --test anya_v0`
    - `cargo fmt --all`
    - `cargo clippy --all-targets --all-features -- -D warnings`
  - Reuse_targets:
    - `examples/capture_benchmark_report.rs`
    - `benches/baseline.rs`
    - `artifacts/benchmark-reports/theta-star-any-angle-benchmark-pack-v0-alpha.json`
    - `artifacts/benchmark-reports/lazy-theta-star-any-angle-benchmark-pack-v0-alpha.json`
    - `docs/benchmark-harness-v0.md`
  - Escalate_if:
    - the current any-angle report shape lacks the information needed to judge
      a third descendant honestly

- [x] T001: add the bounded `Anya` descendant on the shared
  `AnyAnglePathfinder` contract without redesigning the current any-angle
  public surface (owner: worker:019cf268-deca-7f73-b490-847ffc57385f)
  (scope: `src/`, `tests/`, `specs/anya-v0/tasks.md`) (depends: -)
  - Covers: R001, R002, R006
  - Verification_mode: worker
  - DoD:
    - the crate exposes `Anya` as a third concrete any-angle pathfinder on the
      existing contract
    - the implementation preserves geometric legality and exact Euclidean
      path-cost semantics on the current any-angle grid model
    - the packet introduces no movement-model widening or replanning-surface
      work
  - Validation:
    - `cargo test --test anya_v0`
    - `cargo fmt --all`
    - `cargo clippy --all-targets --all-features -- -D warnings`
  - Reuse_targets:
    - `src/any_angle.rs`
    - `src/algorithms/theta_star.rs`
    - `src/algorithms/lazy_theta_star.rs`
    - `src/polygonal.rs`
  - Escalate_if:
    - the smallest honest `Anya` packet requires another any-angle contract
      split instead of reusing the current surface
