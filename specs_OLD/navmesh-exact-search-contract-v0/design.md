# Design -- navmesh-exact-search-contract-v0

## Summary

The repo now has a deterministic manual navmesh substrate with convex cells,
portal adjacency, point location, and reachability validation. The next blocked
frontier is not another geometry packet but the exact-search contract and
oracle surface that future navmesh algorithms need to land honestly.

This packet keeps that gap bounded by adding:

- a stable navmesh algorithm-facing entrypoint
- exact starter navmesh oracle support
- reusable navmesh path-validation helpers

It does not yet implement `Polyanya` or any pragmatic navmesh family.

## Proposed shape

- Add a dedicated navmesh search contract for exact algorithms on `Navmesh`
  plus `NavmeshQuery`.
- Reuse the existing continuous polyline/result semantics where that keeps the
  packet smaller, instead of cloning a third equivalent path/cost surface.
- Widen the starter navmesh fixture pack from reachability-only expectations to
  deterministic exact-path or no-path oracles.
- Add reusable navmesh path-validation helpers and pack-level integration
  coverage so the first exact navmesh algorithm can plug into an existing
  evaluator.

## Packet boundary

This packet should:

- define the stable navmesh exact-search entrypoint
- define exact starter navmesh oracle semantics
- validate witness paths and no-path fixtures deterministically
- prepare the evaluator surface for `polyanya-v0`

This packet does not need:

- `Polyanya`
- channel search / TA* / TRA*
- automatic triangulation from general polygon scenes
- benchmark/report widening for navmesh workloads

## Key design choices

Reuse the current continuous polyline/result types where possible.

Why:

- both raw polygon-scene search and navmesh search still return polylines over
  `Point2` with exact `f64` cost
- the input substrate is what differs, not the output path semantics
- avoiding duplicate result structs keeps the packet smaller and lowers
  invalidation risk before the first navmesh consumer exists

Widen the current navmesh fixture pack instead of creating a second navmesh
oracle file.

Why:

- future exact navmesh families should share one deterministic starter corpus
- the missing gap is evaluator richness, not another geometry representation
- `polyanya-v0` should be able to reuse the same pack immediately

## Verification

- `cargo test`
- `cargo fmt --all`
- `cargo clippy --all-targets --all-features -- -D warnings`
