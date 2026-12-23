# Changelog

## 0.7.2 · 2026-12-23

Fixes HPA* routes on large maps, which 0.7.0 and 0.7.1 could break. Update if
you use `HPAStarBuilder`; existing calls need no changes.

- **HPA\*:** once a prepared map held more than 2^32 path steps or costs, searches
  could return a broken or longer route. A 3400×3400 grid with scattered walls
  and a cluster size of 128 was enough. Larger clusters reach the limit sooner.
- `HPAStarBuilder` returns the new `HierarchicalGridBuildError::GridTooLarge` for
  grids of 2^31 or more cells, counting a one-cell border.

## 0.7.1 · 2026-12-23

Fixes navmesh and polygon routes that 0.7.0 could miss or lengthen. Update if
you use either; existing calls need no changes.

- **Navmesh:** TRA*, TA*, Channel Search and, rarely, prepared Polyanya could
  miss or lengthen a route that runs along an edge shared by two cells. One-shot
  `Polyanya` was not affected.
- **Polygons:** next to obstacle edges shorter than one unit, `VisibilityGraph`
  and `ContinuousShortestPathMap` could miss a route or add a corner when it ran
  almost parallel to the edge. `TopologicalFractureSearch` was not affected.
- API docs and source comments describe the solvers as they work since 0.7.0.

## 0.7.0 · 2026-12-23

Most solvers run faster with the same API and routes. Any-angle, navmesh and
polygon searches gain the most, up to **466×** for `Anya` on a crowded grid
[compared with 0.6.0](https://github.com/bnomei/condor/blob/v0.7.1/README.md#faster-searches-in-070). Update
`condor-for-games` to `0.7`; existing calls need no changes.

- `Anya` and prepared any-angle grids find visible corners with exact integer
  shadowcasting. An open 64×64 grid now prepares in 0.29 ms instead of 103 ms.
- Channel Search, TA* and TRA* check shortcuts one portal at a time instead of
  rescanning the mesh. `Polyanya` is about 3.5× faster on winding meshes.
- Visibility graphs, shortest-path maps and fracture search test only the edges
  a route can use. Scenes with large coordinates keep more of the 0.6.0 checks.
- `MapfStarterPlanner` rules out cells an agent cannot reach in time before it
  searches.
- Field D*, LPA*, D* Lite, Theta*, room search, flow fields, HPA*, A* and jump
  point search repeat less work per cell.

**Changed results:** with cell costs above 2^53, LPA* and D* Lite can break ties
differently from 0.6.0. Their `f64` labels round there, so visit counts can
change and either version can miss a route. Smaller costs are not affected.
`PreparedAnyAngleBuildDiagnostics::retained_bytes` is lower because prepared
grids use less memory.

## 0.6.0 · 2026-12-18

One-shot `Polyanya` took **32% less time** across 33 queries and **64% less**
on five large synthetic meshes [compared with 0.5.0](https://github.com/bnomei/condor/blob/v0.7.1/README.md#polyanya-in-060).
Existing `Polyanya.search(&mesh, query)` calls need no changes.

- For repeated exact routes, call `PolyanyaBuilder.preprocess(&mesh)?` with
  `PreparedNavmeshBuilder` in scope. Reuse `prepared.search(query)?` until
  the mesh or its availability changes, then rebuild the snapshot.
- Polyanya reuses endpoint cells and checks portal crossings in path order.
  Prepared searches also reuse the supporting edges on both sides of each portal.
- TRA* indexes portal midpoints by cell, preserving distinct openings between
  the same two cells. Polygon visibility searches skip distant obstacles using
  a shared bounds tree.
- Dijkstra groups small weighted steps by distance and keeps larger steps in
  a heap. Equal-cost visits still follow row-major order.

## 0.5.0 · 2026-12-18

The six online grid solvers ran **4.44× to 11.16× faster** than 0.4.0 on
the [nine-map benchmark](https://github.com/bnomei/condor/blob/v0.7.1/README.md#grid-search-speedups). All 54 paths,
costs and visit counts matched. Update `condor-for-games` to `0.5`.

- A* and jump point search share a compact priority queue. BFS and Dijkstra
  process whole layers, and room search stores less data for narrow corridors.
- Prepared grids, any-angle search, replanning and multi-agent routing avoid
  repeated work when checking visibility, updating costs and resolving conflicts.
- Polygon and navmesh searches reuse geometric calculations along candidate routes.
- Native `Polyanya` keeps `f64` coordinates and distinguishes separate openings
  between the same cells. The [L-bend query](https://github.com/bnomei/condor/blob/v0.7.1/README.md#polyanya-on-navmeshes)
  dropped from 23.54 µs to 0.61 µs. Removing the adapter also removed 54
  packages from the default Linux dependency graph, including `heapless`.
- `Polyanya` now enforces expansion budgets. `visited_nodes` counts the start
  and expanded intervals, including the goal, instead of triangles in the result.
  Explicit path vertices can cross a chain of portals meeting at that point.
- `ExactNavmeshRouting` now recommends `SolverSurface::Polyanya`. Use
  `TRAStarBuilder` for repeated prepared queries. The navmesh benchmark defaults
  to Polyanya; request `tra-star` explicitly to measure prepared routing.

**Breaking change:** `navmesh::adapter` and `NavmeshSearchError::PolyanyaMeshAdapter`
are gone. With the `polyanya` feature, call `Polyanya.search(&mesh, query)` via
`NavmeshPathfinder` directly. Update exhaustive `SolverSurface` matches for the
new variant.
