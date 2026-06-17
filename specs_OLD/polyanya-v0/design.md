# Design -- polyanya-v0

## Summary

The repo now has a deterministic convex-navmesh substrate plus a reusable exact
navmesh search/evaluator surface. The next bounded step is to land the first
exact online navmesh algorithm on that contract before broadening into
pragmatic navmesh families.

This packet implements an initial dependency-backed `Polyanya` baseline with
tight scope:

- static point-agent convex navmeshes only
- exact mode only
- deterministic integration coverage against the starter navmesh pack
- no benchmark/report widening yet

## Proposed shape

- Reuse the existing navmesh exact-search contract and starter exact navmesh
  oracles.
- Add `Polyanya` as the first concrete navmesh algorithm in `src/`.
- Keep the first packet bounded to deterministic convex-cell navmeshes from the
  current starter pack.

## Algorithm boundary

The first packet should implement a bounded exact online Polyanya baseline:

- adapt the deterministic convex-navmesh fixtures into a Polyanya-compatible
  mesh while preserving portal-subsegment endpoint semantics
- delegate the exact search step to the dependency-backed Polyanya engine
- reconstruct the optimal polyline on the existing navmesh exact-search
  contract
- return explicit no-path when the navmesh query is disconnected
- avoid claiming a native in-repo root-plus-interval implementation in the
  first packet

This packet does not need later navmesh families:

- no channel search / TA* / TRA*
- no automatic triangulation from arbitrary polygon scenes
- no dynamic-update handling
- no agent-radius inflation
- no benchmark/report packets yet

## Key design choices

Reuse the new navmesh exact-search contract.

Why:

- `Polyanya` should be the first algorithm consumer of the reusable navmesh
  evaluator rather than defining its own bespoke result/oracle surface
- the current starter pack is already deterministic and human-auditable
- keeping the algorithm on the existing contract lowers invalidation risk for
  later navmesh families

Stay on deterministic manual convex navmeshes for the first packet.

Why:

- the current starter pack is sufficient to prove bounded exact online search
- raw polygon-scene triangulation/generation policy remains a separate concern
- a small adapter local to the first `Polyanya` packet is a lower-risk bridge
  than jumping straight to a reusable mesh-export packet
- the first packet should prove correctness before the repo invests in wider
  navmesh workloads

## Verification

- `cargo test`
- `cargo fmt --all`
- `cargo clippy --all-targets --all-features -- -D warnings`
