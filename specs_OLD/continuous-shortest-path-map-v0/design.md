# Design -- continuous-shortest-path-map-v0

## Summary

The repo now has a validated polygon-scene substrate, a widened six-scene
continuous evaluator, two exact online algorithms, and a canonical benchmark
wave showing how `VisibilityGraph` and `TopologicalFractureSearch` compare on
the same contract. The next bounded step is to open the repeated-query exact
lane with a source-rooted continuous shortest-path-map surface on that same
raw polygon substrate.

## Proposed shape

- Reuse the existing continuous search/result types in `src/continuous.rs`.
- Add a dedicated repeated-query surface instead of forcing the
  source-preprocessed algorithm into the one-shot `PolygonPathfinder` trait.
- Scope the first packet to static point-agent polygon scenes on the current
  raw obstacle representation.
- Reuse the current polygon-scene validation/oracle semantics and deterministic
  starter pack where possible.

## Packet boundary

This packet should:

- introduce a source-rooted shortest-path-map or continuous-Dijkstra-style
  preprocessing surface for one scene/source pair
- support multiple exact goal queries against that preprocessed state
- validate exact path cost, valid witness geometry, and explicit no-path
  behavior on the current polygon-scene contract

This packet does not need:

- a navmesh or triangulation substrate
- dynamic obstacle support
- new benchmark/report packets for repeated-query throughput
- a third one-shot raw polygon competitor

## Key design choice

Keep repeated-query preprocessing as a separate public surface from the current
one-shot `PolygonPathfinder` trait.

Why:

- a shortest-path-map is fundamentally source-rooted reusable state, not a
  one-shot search call
- the current grid contract is still the right fit for discrete one-shot
  algorithms and should not absorb polygon-specific preprocessing semantics
- the current polygon scene model is already expressive enough for a bounded
  first repeated-query packet

## Verification

- `cargo test`
- `cargo fmt --all`
- `cargo clippy --all-targets --all-features -- -D warnings`
