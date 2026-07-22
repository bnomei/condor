# Architecture

Condor is a layered workspace with one public compatibility facade. Local
dependencies point down the graph; implementation crates and private developer
packages never depend back on the root `condor-pathfinding` package.

## Allowed local dependencies

- `condor-pathfinding` (facade) may depend on `core`, `geometry`, `grid`, and
  `navmesh`.
- `core` is the bottom layer and has no local dependencies. It owns neutral
  primitives plus the generic search outcome and its cost/visit traits.
- `geometry` and `grid` may depend on `core`.
- `navmesh` may depend on `core` and `geometry`.
- `condor-harness` may depend on the four domain crates.
- `condor-bench` may depend on the harness and domain crates.
- `condor-lab` may depend on `condor-bench`.
- The temporary `condor-experiments` package may depend only on domain crates
  while its candidates are moved into their production-family modules.

The transitional graph guard records the exact facade edges that remain while
the other domain slices are extracted. Geometry has no facade dependency after
its direct-ownership cutover.

These rules apply equally to normal, development, build, and target-specific
dependencies. External registry dependencies are outside this local layering
contract.

## Prohibited dependencies

- No domain crate may depend on the root facade, including in
  `dev-dependencies`.
- No harness, benchmark, Lab, experiment, or other private workspace member may
  depend on the root facade.
- No local package may add a dependency that points upward or sideways outside
  the allowed list above.
- New workspace packages require an explicit role in this document and in the
  checked graph guard.

`just architecture-check-package <package>` checks one migrated owner.
`just architecture-check-transitional` accepts only the explicitly frozen
facade back-edges that remain during extraction. `just architecture-check`
enforces the final graph and intentionally fails until all deferred back-edges
are removed.
