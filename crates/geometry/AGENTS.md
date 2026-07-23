# Geometry crate

`condor-pathfinding-geometry` (`condor_geometry`) owns polygon-scene runtime
substrate: continuous search, visibility graphs, source-rooted shortest-path
maps, and topological fracture search.

- Depend only on core and external libraries. Do not import grid, navmesh, or
  the root facade.
- Keep runtime geometry and fixture-free semantics here. The root facade owns
  the current public embedded polygon-pack adapter; harness owns corpus packs
  and conformance; bench owns capture and report evidence.
- Private candidates stay as unreexported sibling modules and use ordinary
  continuous-family routes—never a candidate feature, fixture, or harness.
- Use the explicit `continuous` target for owner smoke coverage. Use harness
  conformance and bench capture routes for corpus-backed or evidence work.
- Follow root `AGENTS.md` for shared hygiene and validation rules.
