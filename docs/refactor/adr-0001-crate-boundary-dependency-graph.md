# ADR-0001: 0.4.0 crate boundaries and dependency direction

- Status: Proposed — pending crates.io package-name confirmation
- Date: 2026-07-21
- Decision drivers:
  - Keep one consumer entrypoint (`condor-pathfinding` / `condor`)
  - Remove runtime coupling to lab/bench/harness/governance payloads
  - Preserve lane-oriented API contracts and curated solver surface
  - Prevent cross-domain cycles during extraction

## Decision

Adopt a non-virtual workspace with one published facade, four published implementation crates, and four private workspace crates.

### Published crates

1. `condor-pathfinding` (facade)
2. `condor-pathfinding-core`
3. `condor-pathfinding-grid`
4. `condor-pathfinding-geometry`
5. `condor-pathfinding-navmesh`

### Private workspace members (directory -> Cargo package)

1. `dev/condor-harness` -> `condor-harness` (`publish = false`)
2. `dev/condor-bench` -> `condor-bench` (`publish = false`)
3. `tools/condor-lab` -> `condor-lab` (`publish = false`)
4. `experiments/condor-experiments` -> `condor-experiments` (`publish = false`)

## Allowed dependency graph

`A -> B` means `A` may directly depend on `B`. This list is exhaustive; transitive reachability does not authorize an unlisted direct dependency.

```text
condor-pathfinding (facade)
  -> condor-pathfinding-core
  -> condor-pathfinding-grid
  -> condor-pathfinding-geometry
  -> condor-pathfinding-navmesh

condor-pathfinding-grid
  -> condor-pathfinding-core

condor-pathfinding-geometry
  -> condor-pathfinding-core

condor-pathfinding-navmesh
  -> condor-pathfinding-core
  -> condor-pathfinding-geometry

condor-harness
  -> condor-pathfinding-core
  -> condor-pathfinding-grid
  -> condor-pathfinding-geometry
  -> condor-pathfinding-navmesh

condor-bench
  -> condor-harness
  -> condor-pathfinding-core
  -> condor-pathfinding-grid
  -> condor-pathfinding-geometry
  -> condor-pathfinding-navmesh

condor-lab
  -> condor-bench
  -> condor-pathfinding (optional for curated runtime invocation)

condor-experiments
  -> condor-pathfinding-core
  -> condor-pathfinding-grid
  -> condor-pathfinding-geometry
  -> condor-pathfinding-navmesh
```

## Prohibited edges

- No published crate depends on any private crate, including through compatibility re-exports; moved harness APIs are intentionally unavailable from the facade.
- No domain crate depends on facade.
- No `grid <-> geometry` cycle.
- No `navmesh -> grid` dependency.
- No runtime dependency on `ratatui`, `crossterm`, `criterion`, or benchmark/story fixture loaders.
- No published crate may embed or load repository benchmark, story, stress, or fixture corpora; domain crates may only provide parsers for consumer-supplied runtime input.

## API compatibility rules

- Keep curated root exports (for example `condor::AStar`) stable where documented.
- Preserve supported module paths such as `condor::algorithms::astar::AStar` through facade shims/re-exports.
- Keep domain-specific traits; do not add a universal cross-model runtime-dispatch trait.
- Treat feature-default changes and fixture/catalog API relocation as 0.4.0 breaking boundary work.

## Consequences

Positive:

- Cleaner runtime dependency graph and package payloads
- Clear ownership per module and lane
- Easier targeted testing and review by domain

Costs:

- Temporary migration complexity while paths/re-exports move
- Release coordination across five published crates
- Explicit compatibility handling for moved loader/catalog APIs

## Enforcement

- Keep this ADR aligned with `docs/refactor/phase-0-architecture-contract.md`.
- Validate dependency direction with `cargo tree` and workspace checks before release.
- Block merges that introduce prohibited edges or reintroduce private-tooling dependencies into runtime crates.
