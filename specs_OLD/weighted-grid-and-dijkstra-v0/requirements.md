# Requirements

## Goal

Add the first weighted-terrain foundation to `condor` and land `Dijkstra` as
the first algorithm that can return correct weighted shortest paths.

## Requirements

- R001. `Grid` shall support a traversal cost greater than zero for walkable
  cells without changing blocked-cell semantics.
- R002. The path/result contract shall support explicit path cost instead of
  assuming that cost always equals cardinal step count.
- R003. Existing uniform-cost algorithms and fixtures shall preserve their
  current behavior on default-cost grids.
- R004. The crate shall expose `Dijkstra` as a public pathfinder.
- R005. `Dijkstra` shall return optimal weighted path cost on deterministic
  weighted toy fixtures.
- R006. `Dijkstra` shall continue to pass the existing uniform correctness pack.
- R007. The implementation shall add deterministic weighted executable fixtures
  for at least one cheaper-detour case, one chokepoint case, and one no-path
  case.
- R008. This packet shall not force the canonical benchmark scenario pack to
  change yet.
