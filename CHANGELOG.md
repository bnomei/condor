# Changelog

## 0.5.0 · 2026-12-18

The six online grid solvers ran **4.44× to 11.16× faster** than 0.4.0 on
the [nine-map benchmark](README.md#grid-search-speedups). All 54 paths,
costs and visit counts matched. Update `condor-for-games` to `0.5` and keep
your existing `condor` imports.

- A* and jump point search share a compact priority queue. BFS and Dijkstra
  process whole layers, and room search stores less data for narrow corridors.
- Prepared grids, any-angle search, replanning and multi-agent routing avoid
  repeated work when checking visibility, updating costs and resolving conflicts.
- Polygon and navmesh searches reuse geometric calculations along candidate routes.
