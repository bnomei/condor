# C061 Continuous Polygonal Foundation Keep

Captured for `pathfinding-algorithm-bakeoff/C061`.

## Hypothesis

If `continuous-polygonal-foundation-v0` lands behind a clean public boundary
and passes repo hygiene, then the deferred continuous lane stops being just an
intake note and becomes a real substrate for later continuous evaluator and
algorithm packets.

## Validation

- inspect `specs/continuous-polygonal-foundation-v0/requirements.md`
- inspect `specs/continuous-polygonal-foundation-v0/design.md`
- inspect `specs/continuous-polygonal-foundation-v0/tasks.md`
- inspect `src/polygonal.rs`
- inspect `src/lib.rs`
- inspect `fixtures/polygon_scene_pack_v0.toml`
- inspect `tests/continuous_polygonal_foundation_v0.rs`
- inspect `tests/support/mod.rs`
- `cargo test`
- `cargo fmt --all`
- `cargo clippy --all-targets --all-features -- -D warnings`

## Results

Implemented surface:

- added `src/polygonal.rs` as the first public continuous polygon-scene module
- re-exported the polygon foundation from `src/lib.rs` without changing the
  grid request/result contract
- added `fixtures/polygon_scene_pack_v0.toml` with deterministic straight-line,
  exact-detour, and explicit no-path starter scenes
- added `tests/continuous_polygonal_foundation_v0.rs`
- extended `tests/support/mod.rs` with polygon-scene oracle assertions

Key evidence:

- the loader now validates simple, pairwise-disjoint obstacle geometry instead
  of accepting malformed polygons or overlapping obstacles
- exact-path and no-path oracle metadata is validated on load, with negative
  unit coverage for malformed witness costs, missing proof targets,
  self-intersections, and overlapping obstacles
- obstacle interiors are blocked while edge/vertex boundary contact remains an
  explicit valid witness-path surface
- the packet adds no continuous search algorithm and leaves the current grid
  manifests, weighted pack, and benchmark/report flow untouched

## Decision

- Keep `continuous-polygonal-foundation-v0`.
- Mark the continuous polygon-scene substrate implemented and validated.
- Use the next cycle to decide whether the continuous lane needs evaluator
  breadth or direct algorithm work next.
