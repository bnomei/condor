# C065 Continuous Competitor Portfolio Research Keep

Captured for `pathfinding-algorithm-bakeoff/C065`.

## Hypothesis

If Tavily-backed research is used to compare the current TFS intake against the
best nearby continuous families, then the repo can turn the continuous lane
from a single research intake into a staged competitor portfolio and can
rerank the next direct comparator more honestly.

## Validation

- inspect `docs/exp-algo.md`
- inspect `docs/pathfinding-program.md`
- inspect `docs/continuous-competitor-portfolio-v0.md`
- inspect `fixtures/polygon_scene_pack_v0.toml`
- inspect `specs/polygon-scene-pack-expansion-v0/tasks.md`
- inspect `specs/topological-fracture-search-v0/requirements.md`
- Tavily search and extract:
  - `https://www.csun.edu/~ctoth/Handbook/chap31.pdf`
  - `https://www.ijcai.org/proceedings/2017/0070.pdf`
  - `http://graphics.ucmerced.edu/publications/2005_IJCAI_Kallmann.pdf`
- `cargo fmt --all`
- `cargo clippy --all-targets --all-features -- -D warnings`

## Results

Continuous competitor slate:

| Family | Primary use case | Required substrate | Decision |
| --- | --- | --- | --- |
| Visibility Graph | sparse static polygon scenes, exact reference baseline | current polygon-scene substrate | first direct comparator |
| Continuous Dijkstra / Shortest Path Map | static domains with repeated queries | current polygon-scene substrate plus repeated-query evaluation | keep for later exact repeated-query lane |
| Polyanya | exact online search on convex navmeshes | future navmesh/triangulation substrate | defer until navmesh exists |
| Channel Search / TA* / TRA* | pragmatic navmesh tradeoffs around approximation and preprocessing | future navmesh/triangulation substrate | defer behind exact navmesh work |

Key evidence:

- visibility-graph search is the cleanest first exact apples-to-apples
  comparator for TFS on the same polygonal shortest-path problem
- continuous Dijkstra / shortest-path maps are a better fit for static
  repeated-query workloads than for the repo's first direct continuous packet
- Polyanya is highly relevant, but only after the repo has a navmesh contract
- Channel Search, TA*, and TRA* are useful pragmatic families, but they are
  not the right first exact comparator for the current raw polygon-scene lane

## Decision

- Keep the research cycle.
- Record the staged competitor slate in
  `docs/continuous-competitor-portfolio-v0.md`.
- Mark `polygon-scene-pack-expansion-v0` as implemented in the control plane.
- Keep `topological-fracture-search-v0` emitted but defer it behind one more
  continuous selection refinement.
- Rerank the next direct continuous comparator toward `visibility-graph-v0`
  instead of treating TFS as the only planned continuous family.
