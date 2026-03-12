# C069 Topological Fracture Search First Wave Keep

Captured for `pathfinding-algorithm-bakeoff/C069`.

## Hypothesis

If `topological-fracture-search-v0` can land on the current continuous
polygon-scene contract and match the widened six-scene pack oracles, then the
repo will have its first direct exact continuous comparison pair instead of a
single baseline plus a research note.

## Validation

- inspect `specs/topological-fracture-search-v0/requirements.md`
- inspect `specs/topological-fracture-search-v0/design.md`
- inspect `specs/topological-fracture-search-v0/tasks.md`
- inspect `docs/exp-algo.md`
- inspect `src/topological_fracture_search.rs`
- inspect `tests/topological_fracture_search_v0.rs`
- `cargo test`
- `cargo fmt --all`
- `cargo clippy --all-targets --all-features -- -D warnings`

## Results

Implemented surface:

- added `TopologicalFractureSearch` in `src/topological_fracture_search.rs`
  as a bounded branch-and-fracture search over obstacle perimeter chains on
  the existing continuous contract
- exported the new continuous algorithm from `src/lib.rs` without changing the
  grid API or benchmark-report schema
- added deterministic pack-level integration in
  `tests/topological_fracture_search_v0.rs`
- compared TFS against `VisibilityGraph` on the widened polygon pack by exact
  cost, valid-path semantics, and explicit no-path behavior

Key evidence:

- TFS now matches the widened polygon-scene pack oracles across `6` scenes:
  `4` exact-cost scenes and `2` explicit no-path separator scenes
- TFS matches `VisibilityGraph` path cost on all reachable scenes in the
  current pack
- the first fracture implementation had an overconstraint bug on the slalom
  scene, and the kept fix was to validate branch entry/exit rays against the
  currently fractured obstacle only so later obstacles can be resolved by
  later fractures

## Decision

- Keep `topological-fracture-search-v0`.
- Mark the continuous lane as having its first direct exact comparison pair:
  `VisibilityGraph` and `TopologicalFractureSearch`.
- Shift the next continuous selection toward benchmark/reporting for that pair
  before another continuous family is added.
