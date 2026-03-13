# C078 Polyanya First Wave Keep

Captured for `pathfinding-algorithm-bakeoff/C078`.

## Hypothesis

If `polyanya-v0` can land on the current deterministic manual navmesh pack
without changing the grid API or the raw polygon one-shot contract, then the
repo will open its first exact online navmesh lane on the reusable exact
navmesh search/evaluator surface instead of leaving the continuous navmesh
branch stuck at substrate-only work.

## Validation

- inspect `specs/polyanya-v0/requirements.md`
- inspect `specs/polyanya-v0/design.md`
- inspect `specs/polyanya-v0/tasks.md`
- inspect `src/polyanya.rs`
- inspect `src/lib.rs`
- inspect `tests/polyanya_v0.rs`
- `cargo test`
- `cargo fmt --all`
- `cargo clippy --all-targets --all-features -- -D warnings`

## Results

Implemented surface:

- added `Polyanya` as the first concrete navmesh algorithm on the reusable
  `NavmeshPathfinder` contract
- adapted the deterministic manual navmesh substrate into a Polyanya-compatible
  triangulated mesh while preserving declared portal-endpoint sharing and
  blocking non-portal boundary continuations
- added deterministic starter-pack integration coverage for reachable exact
  fixtures and explicit no-path behavior
- hardened benchmark-capture temp-dir cleanup so full-suite validation remains
  stable while the navmesh packet lands

Key evidence:

- the new `Polyanya` surface now solves the starter exact straight and bend
  fixtures while preserving exact `f64` path cost and legal witness polylines
- the bend fixture now exercises the real portal-subsegment corner semantics
  the exact navmesh lane needs
- disconnected starter fixtures still return explicit no-path instead of a
  bogus route

## Decision

- Keep `polyanya-v0`.
- Mark the first exact navmesh algorithm lane as open.
- Shift the next continuous selection toward extracting the exact mesh-adapter
  bridge the first wave proved reusable, rather than jumping straight to a
  later pragmatic navmesh family.
