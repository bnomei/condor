# Design -- anya-v0

## Summary

The any-angle lane already has the substrate that a third descendant packet
needs:

- a public `AnyAnglePathfinder` contract
- shared line-of-sight helpers and no-corner-cut movement semantics
- `ThetaStar` and `LazyThetaStar` as the first two bounded baselines
- a deterministic any-angle benchmark pack plus canonical capture surface

The next honest packet is therefore not another contract change. It is the
next descendant on that contract: `Anya`.

This packet should stay tight:

- reuse the current any-angle grid request/result/path contract
- allow any interval or root-search internals to stay private implementation
  detail
- keep the existing benchmark-pack manifest format
- generalize the current any-angle benchmark/report surface instead of
  inventing a new schema
- defer `field-d-star-v0` and broader movement-model widening

## Research basis

- Local discovery:
  `src/any_angle.rs`, `src/algorithms/theta_star.rs`,
  `src/algorithms/lazy_theta_star.rs`,
  `fixtures/any_angle_benchmark_pack_v0.toml`,
  `examples/capture_benchmark_report.rs`, and `benches/baseline.rs`
- Existing control-plane basis:
  `specs/any-angle-grid-foundation-v0/`,
  `specs/lazy-theta-star-v0/`, and `docs/pathfinding-program.md`

Planning implication:

- treat `Anya` as a descendant on the existing any-angle lane
- preserve the current grid-vertex request semantics and no-corner-cut rule
- keep interval-specific search state internal to the implementation
- reuse the existing any-angle capture/report shape by making algorithm
  selection explicit instead of adding a second artifact schema

## Proposed shape

- Add `Anya` as a third concrete `AnyAnglePathfinder` implementation in
  `src/`.
- Reuse the existing deterministic any-angle scenarios and exact expected
  outcomes for starter validation.
- Extend deterministic any-angle coverage so `ThetaStar`, `LazyThetaStar`, and
  `Anya` run on the same scenarios.
- Generalize the any-angle benchmark/report surface so it can capture a
  canonical artifact for all three algorithms without changing the report
  schema.
- Add the first canonical `Anya` report artifact and keep `field-d-star-v0`
  plus broader pragmatic-navmesh rebundling explicitly deferred.

## Key design choices

Reuse the existing `AnyAnglePathfinder` contract.

Why:

- `any-angle-grid-foundation-v0` explicitly prepared the lane for descendants
  such as `LazyThetaStar` and `Anya`
- the current any-angle request/result/path surface already models float-cost
  polyline outputs cleanly
- a second any-angle API would raise invalidation risk for later descendants

Keep the first `Anya` packet on the current any-angle public surface.

Why:

- the current any-angle scenarios and validators already judge this surface
  honestly
- the goal of this packet is optimal any-angle search on the existing lane,
  not another movement-model expansion
- `field-d-star-v0` belongs to a later packet on a different replanning lane

Generalize the current any-angle capture path instead of inventing a new
schema.

Why:

- the existing report shape already captures the current any-angle metrics
- the current multi-algorithm capture path is the smallest bottleneck to
  remove for a third descendant
- keeping one any-angle artifact shape lowers comparison friction for later
  descendants

## Verification

- `cargo test --test anya_v0`
- `cargo fmt --all`
- `cargo clippy --all-targets --all-features -- -D warnings`
