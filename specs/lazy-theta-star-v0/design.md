# Design -- lazy-theta-star-v0

## Summary

The any-angle lane already has the substrate that a descendant packet needs:

- a public `AnyAnglePathfinder` contract
- shared line-of-sight helpers and no-corner-cut movement semantics
- `ThetaStar` as the first bounded baseline
- a deterministic any-angle benchmark pack plus canonical capture surface

The next honest packet is therefore not another contract change. It is the
first descendant on that contract: `LazyThetaStar`.

This packet should stay tight:

- reuse the current any-angle grid request/result/path contract
- keep the existing benchmark-pack manifest format
- generalize the current any-angle benchmark/report surface instead of
  inventing a new schema
- defer `Anya` and broader any-angle widening

## Research basis

- Theta*:
  `http://idm-lab.org/bib/abstracts/papers/aaai07a.pdf`
- Lazy Theta*:
  `http://idm-lab.org/bib/abstracts/papers/socs10a.pdf`
- Local discovery:
  `src/any_angle.rs`, `src/algorithms/theta_star.rs`,
  `fixtures/any_angle_benchmark_pack_v0.toml`,
  `examples/capture_benchmark_report.rs`, and `benches/baseline.rs`

Planning implication:

- treat `LazyThetaStar` as a descendant on the existing any-angle lane
- preserve the current grid-vertex request semantics and no-corner-cut rule
- reuse the existing any-angle capture/report shape by making algorithm
  selection explicit instead of adding a second artifact schema

## Proposed shape

- Add `LazyThetaStar` as a second concrete `AnyAnglePathfinder`
  implementation in `src/`.
- Reuse the existing deterministic any-angle scenarios and exact expected
  outcomes for starter validation.
- Extend deterministic any-angle coverage so both `ThetaStar` and
  `LazyThetaStar` run on the same scenarios.
- Generalize the any-angle benchmark/report surface so it can capture a
  canonical artifact for either algorithm without changing the report schema.
- Add the first canonical `LazyThetaStar` report artifact and keep `Anya`
  explicitly deferred.

## Key design choices

Reuse the existing `AnyAnglePathfinder` contract.

Why:

- `any-angle-grid-foundation-v0` explicitly prepared the lane for descendants
  such as `LazyThetaStar`
- the current any-angle request/result/path surface already models float-cost
  polyline outputs cleanly
- a second any-angle API would raise invalidation risk for later descendants

Keep the first `LazyThetaStar` packet on the current grid-vertex any-angle
surface.

Why:

- the current any-angle scenarios and validators already judge this surface
  honestly
- the goal of this packet is deferred line-of-sight evaluation on the existing
  lane, not another movement-model expansion
- `Anya` belongs to a later packet on the same contract

Generalize the current any-angle capture path instead of inventing a new
schema.

Why:

- the existing report shape already captures the current any-angle metrics
- the current hard-coded `ThetaStar` path is the smallest bottleneck to remove
- keeping one any-angle artifact shape lowers comparison friction for later
  descendants

## Verification

- `cargo test --test lazy_theta_star_v0`
- `cargo fmt --all`
- `cargo clippy --all-targets --all-features -- -D warnings`
