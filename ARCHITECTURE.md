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
  primitives and the generic search outcome with its cost/visit traits.
- `geometry` and `grid` may depend on `core`.
- `navmesh` may depend on `core` and `geometry`.
- `condor-harness` may depend on the four domain crates.
- `condor-bench` may depend on the harness and domain crates.
- `condor-lab` depends on `condor-bench` for its read-only developer catalog
  projection; it has no direct facade, domain, or core dependency. The facade
  remains the owner of the public solver-portfolio contract.

Private algorithm candidates live beside mature algorithms in the owning
domain crate. They remain private and unreexported until an explicit promotion
decision, but use that family's ordinary source, fixture, and validation route;
there is no separate experiment package or harness.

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
- No package may depend on the root facade outside the exact deferred
  harness/bench development edges accepted by `just architecture-check-transitional`.
- No local package may add a dependency that points upward or sideways outside
  the allowed list above.
- New workspace packages require an explicit role in this document and in the
  checked graph guard.

`just architecture-check-package <package>` checks one migrated owner.
`just architecture-check-transitional` and `just architecture-check` enforce
the exact deferred facade-edge set: the harness and bench dev edges. They also
verify that the harness-owned polygon-pack copies remain byte-identical to the
root public packs.
