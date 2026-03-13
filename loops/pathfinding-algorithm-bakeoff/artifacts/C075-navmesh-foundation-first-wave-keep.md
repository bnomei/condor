# C075 Navmesh Foundation First Wave Keep

Captured for `pathfinding-algorithm-bakeoff/C075`.

## Hypothesis

If `navmesh-foundation-v0` can land as a deterministic manual substrate
without changing the grid API or the raw polygon one-shot contract, then the
repo will have the missing continuous navmesh contract needed before
`polyanya-v0` and later navmesh-family work.

## Validation

- inspect `specs/navmesh-foundation-v0/requirements.md`
- inspect `specs/navmesh-foundation-v0/design.md`
- inspect `specs/navmesh-foundation-v0/tasks.md`
- inspect `src/navmesh.rs`
- inspect `fixtures/navmesh_pack_v0.toml`
- inspect `tests/navmesh_foundation_v0.rs`
- `cargo test`
- `cargo fmt --all`
- `cargo clippy --all-targets --all-features -- -D warnings`

## Results

Implemented surface:

- added a dedicated `navmesh` module with convex-cell, portal, fixture-pack,
  and query-result types that stay separate from both the grid `Pathfinder`
  contract and the raw polygon one-shot `PolygonPathfinder` surface
- implemented deterministic validation for convexity, duplicate cell ids,
  portal boundary membership, fixture expectation consistency, and
  outside-coverage query rejection
- added a starter manual navmesh fixture pack with connected, multi-cell
  traversal, and disconnected island cases
- added pack-level integration coverage for point placement, adjacency
  traversal, invalid endpoints, and no-path semantics

Key evidence:

- the navmesh substrate now loads three deterministic starter fixtures from a
  repo-tracked manifest
- fixture loading rejects semantically inconsistent metadata instead of only
  validating raw geometry
- the new substrate has explicit `InvalidStart`, `InvalidGoal`, `Connected`,
  and `NoPath` query outcomes on the public surface

## Decision

- Keep `navmesh-foundation-v0`.
- Mark the deterministic manual navmesh substrate as open.
- Shift the next continuous selection toward `polyanya-v0` or another
  navmesh-family packet that consumes the new substrate instead of reopening
  raw polygon groundwork.
