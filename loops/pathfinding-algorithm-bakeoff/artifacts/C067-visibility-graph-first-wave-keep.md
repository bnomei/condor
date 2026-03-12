# C067 Visibility Graph First Wave Keep

Captured for `pathfinding-algorithm-bakeoff/C067`.

## Hypothesis

If `visibility-graph-v0` lands on the current polygon-scene contract without
changing the grid API, then the repo will have its first canonical exact
continuous baseline and can judge TFS against a real apples-to-apples
comparator instead of a research note.

## Validation

- inspect `specs/visibility-graph-v0/requirements.md`
- inspect `specs/visibility-graph-v0/design.md`
- inspect `specs/visibility-graph-v0/tasks.md`
- inspect `src/continuous.rs`
- inspect `src/polygonal.rs`
- inspect `src/visibility_graph.rs`
- inspect `tests/support/mod.rs`
- inspect `tests/visibility_graph_v0.rs`
- `cargo test`
- `cargo fmt --all`
- `cargo clippy --all-targets --all-features -- -D warnings`

## Results

Implemented surface:

- added a separate continuous search contract in `src/continuous.rs` with
  `PolygonPath`, `PolygonSearchStats`, `PolygonSearchResult`, and
  `PolygonPathfinder`
- added `VisibilityGraph` in `src/visibility_graph.rs` as the first exact
  polygon-scene pathfinder over `start`, `goal`, and obstacle vertices
- exported the continuous lane cleanly from `src/lib.rs` without changing the
  current grid `Pathfinder` trait or grid result types
- widened the shared test-helper surface in `tests/support/mod.rs` and added
  deterministic end-to-end coverage in `tests/visibility_graph_v0.rs`
- preserved the separator semantics in `src/polygonal.rs` by treating obstacle
  edges that coincide with the world boundary as sealed instead of allowing
  false no-clearance sliding paths

Key evidence:

- the continuous pack now has `6` deterministic scenes under one exact
  baseline: `4` exact-cost scenes and `2` explicit no-path separator scenes
- `VisibilityGraph` matches the widened polygon-scene pack oracles end to end
  without changing grid manifests, weighted manifests, or benchmark-report
  schema
- the repo now has one canonical exact polygonal comparator that future TFS
  work can be measured against honestly

## Decision

- Keep `visibility-graph-v0`.
- Mark the continuous lane as having its first exact comparator baseline.
- Promote `topological-fracture-search-v0` from deferred research intake to
  the next ready continuous implementation packet.
