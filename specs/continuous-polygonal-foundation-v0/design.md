# Design -- continuous-polygonal-foundation-v0

## Summary

`docs/exp-algo.md` keeps Topological Fracture Search in the long-range
portfolio, but the repo still lacks the substrate that any exact continuous
polygonal algorithm would need:

- a stable bounded-world polygon scene model
- deterministic starter fixtures
- exact/no-path oracle metadata
- test-local validation helpers

This packet creates that foundation without implementing a continuous search
algorithm yet.

## Key design choice

Use a bounded walkable world boundary with interior obstacle polygons rather
than an unbounded obstacle field.

Why:

- pure unbounded `R^2` minus bounded obstacles does not naturally express
  meaningful no-path fixtures
- bounded worlds map cleanly to exact reachable and blocked toy scenes
- later continuous algorithms can still treat the outer boundary as another
  geometric constraint

## Proposed shape

- Add a new public continuous foundation module, likely `src/polygonal/`, with
  types such as:
  - `Point2`
  - `Polygon`
  - `PolygonScene`
  - `PolygonSearchRequest`
  - enforce simple, pairwise-disjoint obstacle validation at load/scene
    validation time
- Add a manifest-backed starter pack, likely
  `fixtures/polygon_scene_pack_v0.toml`, with tiny deterministic scenes such
  as:
  - empty straight-line scene
  - single-obstacle detour scene with exact Euclidean optimum
  - bounded blocked scene with explicit no-path expectation
- Add test-local helpers under `tests/support/` for:
  - scene invariant checks
  - polyline validity against world boundary and obstacles
  - exact-cost and no-path assertions from fixture metadata
- Add an integration pack that loads the polygon-scene manifest and validates
  the starter oracle metadata without implementing TFS yet.

## Semantic choices

- Obstacle interiors are blocked, but obstacle edges and vertices are valid
  boundary-contact surfaces for exact witness paths.
- The starter no-path proof surface is intentionally narrow: a
  `boundary-separator` proof kind is enough for the initial blocked toy scene
  and can widen later if richer continuous oracle families become necessary.

## Boundaries

- Do not implement TFS, visibility graphs, or any continuous search algorithm.
- Do not change `SearchRequest`, `SearchResult`, or the current grid modules.
- Do not widen the benchmark harness in this packet; later continuous benchmark
  work can build on the new scene manifest.
- Do not mix continuous scenes into the existing grid benchmark manifests.

## Discovery findings

- `docs/exp-algo.md` makes TFS promising, but it assumes polygon-scene
  geometry, taut-path reasoning, and exact Euclidean costs that the repo does
  not currently model.
- `docs/pathfinding-program.md` already says no direct TFS implementation
  should happen before polygon-scene corpus, oracle, and API foundations
  exist.
- The current weighted bakeoff is in honest selection mode after `C059`, so a
  bounded foundation packet has higher leverage than forcing another
  under-bounded weighted mechanism branch.

## Verification

- `cargo test`
- `cargo fmt --all`
- `cargo clippy --all-targets --all-features -- -D warnings`
