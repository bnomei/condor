# Architecture

Condor is a layered workspace with one public compatibility facade. Local
dependencies point down the graph; implementation crates and private developer
packages never depend back on the root `condor-pathfinding` package.

The root package owns the curated public names, the embedded public polygon
packs, and the solver-portfolio catalog. Domain runtime implementations live in
their owner crates and are re-exported behind the matching root feature; the
facade contains no `#[path]` inclusion of workspace package sources. Its package
archive therefore selects versioned domain dependencies instead of embedding
nested workspace packages.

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
the remaining domain slices are extracted. Geometry and grid have no facade
dependency after their direct-ownership cutovers.

These rules apply equally to normal, development, build, and target-specific
dependencies. External registry dependencies are outside this local layering
contract.

## Prohibited dependencies

- The harness and bench retain only dev-dependencies on the root facade for
  black-box test and conformance consumers. Those dev targets still exercise
  the facade across multiple algorithm families; the exception is package-edge
  scoped, not polygon-only. Their normal and build dependency edges point
  directly to owner crates.
- `condor-lab` remains one explicitly recorded normal facade edge until T008
  moves that consumer; it is not a permission for any other facade edge.
- No package may depend on the root facade outside the exact deferred edges
  accepted by `just architecture-check-transitional`.
- No local package may add a dependency that points upward or sideways outside
  the allowed list above.
- New workspace packages require an explicit role in this document and in the
  checked graph guard.

`just architecture-check-package <package>` checks one migrated owner.
`just architecture-check-transitional` and `just architecture-check` both
enforce the exact current-phase facade-edge set: harness and bench dev edges,
plus the Lab normal edge retained until T008. They also verify that the
harness-owned polygon-pack copies remain byte-identical to the root public
packs. T008 removes the Lab allowance; the final no-facade-back-edge graph is
then made the required set.
