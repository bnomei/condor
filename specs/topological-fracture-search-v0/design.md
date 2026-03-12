# Design -- topological-fracture-search-v0

## Summary

The repo now has a validated polygon-scene substrate, a widened six-scene
continuous evaluator, and a canonical exact `VisibilityGraph` baseline. The
next bounded step is to land `TopologicalFractureSearch` on that same contract
so the repo can make its first direct continuous comparison honestly.

This packet implements an initial `TopologicalFractureSearch` descendant
inspired by `docs/exp-algo.md`, but scopes it tightly:

- static point-agent polygon scenes only
- exact mode only
- deterministic integration coverage against the current polygon scene pack
- no benchmark/report widening yet

## Proposed shape

- Reuse the existing continuous search/result surface in `src/continuous.rs`.
- Add `TopologicalFractureSearch` as the next concrete continuous algorithm.
- Reuse the existing bounded-world scene model, oracle semantics, exact
  witness validation helpers, and `VisibilityGraph` baseline semantics.

## Algorithm boundary

The first packet should implement a bounded exact branch-and-fracture search:

- start from the straight segment `S -> G`
- detect the first colliding obstacle against the current polyline
- branch around the obstacle by splicing one perimeter chain or the other into
  the anchor sequence
- tauten/simplify the anchor sequence into a polyline candidate
- prioritize candidates by exact Euclidean cost
- stop on the first collision-free candidate

This packet does not need the full paper surface:

- no BVH requirement if the current small evaluator does not need it
- no anytime mode
- no dynamic-update support
- no agent-radius inflation

## Key design choice

Reuse the existing continuous contract and keep it separate from the grid
contract.

Why:

- continuous paths are polylines over `Point2`, not grid `Path`
- continuous cost is `f64`, not integer cell cost
- the current grid `SearchStats` fields are not the right semantic surface for
  continuous fracture search
- `visibility-graph-v0` already proves the contract is expressive enough for
  exact polygon-scene search

## Verification

- `cargo test`
- `cargo fmt --all`
- `cargo clippy --all-targets --all-features -- -D warnings`
