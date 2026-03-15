# Tasks -- lazy-theta-star-v0

Meta:
- Spec: lazy-theta-star-v0 -- first descendant on the shared any-angle grid
  lane
- Depends on: `any-angle-grid-foundation-v0`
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

- [x] T001: add the first bounded `LazyThetaStar` descendant on the shared
  `AnyAnglePathfinder` contract without redesigning the current any-angle
  public surface (owner: mayor) (scope: `src/`) (depends: -)
  - Covers: R001, R002, R006
  - Verification_mode: mayor
  - DoD:
    - the crate exposes `LazyThetaStar` as a second concrete any-angle
      pathfinder on the existing contract
    - the implementation preserves geometric legality and exact Euclidean
      path-cost semantics on the current any-angle grid model
    - the packet introduces no `Anya` or movement-model widening work
  - Validation:
    - `cargo test --test lazy_theta_star_v0`
  - Reuse_targets:
    - `src/any_angle.rs`
    - `src/algorithms/theta_star.rs`
    - `src/polygonal.rs`
  - Escalate_if:
    - the smallest honest `LazyThetaStar` packet requires another any-angle
      contract split instead of reusing the current surface

- [x] T002: extend deterministic any-angle coverage so `ThetaStar` and
  `LazyThetaStar` are judged on the same repo-tracked scenarios and expected
  outcomes (owner: mayor) (scope: `tests/`) (depends: T001)
  - Covers: R002, R003, R005
  - Verification_mode: mayor
  - DoD:
    - the existing any-angle scenario pack is reused without a fixture-format
      change
    - shared tests assert geometric legality, exact-cost, and no-path behavior
      for `LazyThetaStar`
    - the current `ThetaStar` coverage stays green on the same scenarios
  - Validation:
    - `cargo test --test lazy_theta_star_v0`
  - Reuse_targets:
    - `fixtures/any_angle_benchmark_pack_v0.toml`
    - `tests/support/mod.rs`
    - `src/algorithms/theta_star.rs`
  - Escalate_if:
    - the current any-angle scenarios are too narrow to distinguish descendant
      behavior honestly without a fixture-widening packet first

- [x] T003: generalize the any-angle benchmark/report surface so it can emit a
  canonical `LazyThetaStar` artifact without changing the current report
  schema, then document the remaining deferred descendants (owner: mayor)
  (scope: `artifacts/benchmark-reports/`, `benches/`, `docs/`, `examples/`,
  `specs/`) (depends: T001, T002)
  - Covers: R003, R004, R005, R006
  - Verification_mode: mayor
  - DoD:
    - the any-angle benchmark lane can run both `ThetaStar` and
      `LazyThetaStar`
    - a canonical `LazyThetaStar` artifact exists beside the current
      `ThetaStar` artifact
    - docs keep `Anya` explicitly deferred
  - Validation:
    - `cargo test --test lazy_theta_star_v0`
    - `cargo fmt --all`
    - `cargo clippy --all-targets --all-features -- -D warnings`
  - Reuse_targets:
    - `examples/capture_benchmark_report.rs`
    - `benches/baseline.rs`
    - `artifacts/benchmark-reports/theta-star-any-angle-benchmark-pack-v0-alpha.json`
    - `docs/benchmark-harness-v0.md`
  - Escalate_if:
    - the current any-angle report shape lacks the information needed to judge
      a second descendant honestly
