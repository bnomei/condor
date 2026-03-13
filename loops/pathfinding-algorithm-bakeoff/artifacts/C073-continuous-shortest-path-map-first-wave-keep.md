# C073 Continuous Shortest Path Map First Wave Keep

Captured for `pathfinding-algorithm-bakeoff/C073`.

## Hypothesis

If `continuous-shortest-path-map-v0` can land on the current raw
polygon-scene contract without changing the grid API or the one-shot
`PolygonPathfinder` surface, then the repo will open its first repeated-query
exact continuous lane and can move the next continuous selection toward
navmesh-specific substrate work instead of another raw polygon refill.

## Validation

- inspect `specs/continuous-shortest-path-map-v0/requirements.md`
- inspect `specs/continuous-shortest-path-map-v0/design.md`
- inspect `specs/continuous-shortest-path-map-v0/tasks.md`
- inspect `src/shortest_path_map.rs`
- inspect `src/polygonal.rs`
- inspect `tests/continuous_shortest_path_map_v0.rs`
- `cargo test`
- `cargo fmt --all`
- `cargo clippy --all-targets --all-features -- -D warnings`

## Results

Implemented surface:

- added a dedicated `shortest_path_map` module and kept the repeated-query
  traits separate from the one-shot `continuous` module
- implemented `ContinuousShortestPathMapBuilder` and
  `ContinuousShortestPathMap` as the first source-rooted exact descendant on
  the current raw polygon-scene substrate
- tightened polygon-scene validation with source/goal-specific helpers that
  both the builder and query path reuse
- added deterministic integration coverage for pack-wide oracle parity and an
  explicit multi-goal reuse case against `VisibilityGraph`

Key evidence:

- the source-rooted map matches the current polygon-scene pack oracles on `6`
  scenes
- one preprocessed map now answers multiple exact goal queries on the same
  scene/source pair while matching `VisibilityGraph` cost on the explicit
  reuse case
- the repeated-query surface stays separate from both the grid
  `Pathfinder` contract and the one-shot `PolygonPathfinder` contract

## Decision

- Keep `continuous-shortest-path-map-v0`.
- Mark the repeated-query exact polygonal lane as open on the current raw
  substrate.
- Shift the next continuous selection toward triangulation/navmesh substrate
  work before `polyanya-v0` or other navmesh-specific families.
