# Design -- continuous-algorithm-comparison-benchmark-v0

## Summary

The repo now has two exact continuous algorithms on the same six-scene
polygon pack: `VisibilityGraph` and `TopologicalFractureSearch`. The next
bounded step is to give that pair the same benchmark/report treatment the grid
portfolio already has before adding another continuous family.

## Proposed shape

- Reuse the existing polygon-scene pack as the continuous benchmark corpus.
- Add a continuous benchmark entry point, either as a dedicated bench or as a
  bounded extension of the current benchmark surface, without disturbing the
  frozen grid packs.
- Reuse the existing report/support patterns where possible so continuous
  reports and pairwise comparison artifacts look like the current grid
  artifacts.

## Packet boundary

This packet should:

- benchmark `VisibilityGraph` and `TopologicalFractureSearch`
- capture canonical report artifacts for both
- generate one pairwise comparison artifact on the same pack

This packet does not need:

- a third continuous algorithm family
- repeated-query preprocessing
- navmesh or triangulation work
- polygon-scene pack expansion beyond the current six-scene evaluator

## Verification

- `cargo check --benches --examples`
- `cargo test`
- `cargo fmt --all`
- `cargo clippy --all-targets --all-features -- -D warnings`
