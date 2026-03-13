# Continuous Competitor Portfolio v0

This note turns the continuous lane from a single TFS research intake into a
staged comparison portfolio.

The goal is not to replace `docs/exp-algo.md`.
The goal is to decide which continuous competitors should enter the repo, in
what order, and for which use cases.

## Decision Summary

- TFS should not be the only planned continuous algorithm.
- The first direct apples-to-apples continuous comparator should be an exact
  visibility-graph baseline.
- Later continuous families should be introduced only when their substrate is
  ready instead of mixing raw polygon scenes, navmesh methods, and
  preprocessing-heavy methods into one packet.
- Rasterized grid `AStar` can remain a cross-model sanity check, but it is not
  the main comparator for exact polygonal pathfinding.

## Primary Competitor Families

### 1. Visibility Graph

Use when:

- sparse static polygon scenes
- low-to-moderate obstacle vertex counts
- exact reference behavior matters more than preprocessing cost

Why it belongs early:

- it solves the same exact polygonal shortest-path problem as TFS
- it is the cleanest correctness/reference baseline for the first continuous
  bakeoff
- it gives the repo a simple answer to "is TFS actually better than a standard
  exact construction on this scene family?"

Expected strengths:

- exact Euclidean shortest paths
- conceptually simple baseline
- strong fit for the current six-scene polygon pack

Expected weaknesses:

- worst-case quadratic visibility graph size
- not the best long-term story for dense obstacle fields or repeated dynamic
  updates

Repo gating:

- current polygon-scene substrate is already sufficient
- no navmesh substrate is required

### 2. Continuous Dijkstra / Shortest Path Map

Use when:

- the map is static
- there are many repeated queries on one domain
- single-source or preprocessed-query performance matters

Why it belongs in the portfolio:

- it is the strongest exact "preprocess once, answer many queries" family
- it gives the repo a very different exact baseline than TFS
- it exposes a real tradeoff between query speed and preprocessing complexity

Expected strengths:

- exact shortest paths
- strong repeated-query performance once the map is built
- useful for single-source services and static worlds

Expected weaknesses:

- more complex preprocessing than a direct visibility graph
- less attractive for dynamic obstacle updates
- not the cheapest first implementation packet

Repo gating:

- current raw polygon scenes are enough for a first single-source packet
- repeated-query harness support should exist before treating it as a serious
  benchmark lane

### 3. Polyanya

Use when:

- the world is already represented as a convex navmesh
- online exact search matters
- game-style or simulation-style workloads need flexibility without giving up
  optimality

Why it belongs later:

- it is a strong exact online competitor, but on a navmesh substrate rather
  than the repo's current raw polygon-scene substrate
- it becomes highly relevant once the project adds triangulation/navmesh
  support

Expected strengths:

- exact online search on navigation meshes
- strong fit for dynamic-ish game workflows where heavy preprocessing is
  undesirable
- lower-density search surface than dense grids

Expected weaknesses:

- requires navmesh generation and maintenance
- not a direct first comparator until the repo has a navmesh contract

Repo gating:

- needs a navmesh layer first
- on this repo, the smaller exact navmesh search/evaluator packet has now
  landed, so `Polyanya` can reuse stable navmesh oracles instead of defining
  them ad hoc

### 4. Channel Search / TA* / TRA* Family

Use when:

- the target workload is production-ish navmesh navigation
- approximation or preprocessing tradeoffs are acceptable
- the project wants pragmatic game-style baselines in addition to exact ones

Why it belongs as one family:

- these methods share a common navmesh/channel substrate
- together they span the main practical tradeoffs:
  approximate single-shot, repeated refinement, and preprocessing-heavy speedup

Expected strengths:

- practical comparison targets for game-style navigation
- useful once the repo wants "fast enough" competitors, not only exact ones

Expected weaknesses:

- not the cleanest first exact comparator for TFS
- TA* and TRA* move the comparison toward approximation and preprocessing
  policy, not only raw geometric correctness

Repo gating:

- needs the same navmesh substrate as Polyanya
- best introduced after at least one exact navmesh algorithm exists

## Recommended Rollout

1. `visibility-graph-v0` (implemented)
   This should be the first direct exact continuous comparator.
2. `topological-fracture-search-v0` (implemented)
   TFS should enter after the repo has one canonical exact polygonal baseline.
3. `continuous-shortest-path-map-v0` (implemented)
   This should open the repeated-query exact lane for static scenes.
4. `navmesh-foundation-v0` (implemented)
   This should freeze a deterministic navmesh contract before any exact or
   pragmatic navmesh-family packet lands.
5. `navmesh-exact-search-contract-v0` (implemented)
   This now provides the reusable exact navmesh search/evaluator surface
   before the first algorithm packet.
6. `polyanya-v0` (implemented)
   This now opens the exact navmesh lane on the starter deterministic
   navmesh pack.
7. `navmesh-exact-mesh-adapter-v0`
   This should extract the reusable exact adapter bridge the first Polyanya
   wave proved necessary before later navmesh families rely on it implicitly.
8. `channel-search-family-v0` (optional)
   This should open the pragmatic navmesh tradeoff lane after the exact
   navmesh lane and reusable exact adapter surface exist.

## Use-Case Map

- Sparse static polygon scenes:
  `VisibilityGraph` first, then `TFS`
- Macro-obstacle open arenas with memory pressure:
  `TFS` against `VisibilityGraph`
- Static domains with many repeated queries:
  `ContinuousDijkstra` / `ShortestPathMap`
- Convex navmesh worlds with online exact search:
  `Polyanya`
- Production-style navmesh tradeoffs where approximation or preprocessing is
  acceptable:
  `Channel Search` / `TA*` / `TRA*`

## Source Notes

Primary sources used for this portfolio:

- Joseph S.B. Mitchell, "Shortest Paths and Networks" (Handbook survey, 2017):
  visibility graphs and continuous Dijkstra / shortest path maps
  https://www.csun.edu/~ctoth/Handbook/chap31.pdf
- Michael Cui, Daniel Harabor, Alban Grastien, "Compromise-free Pathfinding on
  a Navigation Mesh" (IJCAI 2017): Polyanya plus comparative positioning of
  Channel Search, TA*, and TRA*
  https://www.ijcai.org/proceedings/2017/0070.pdf
- Marcelo Kallmann, "Path Planning in Triangulations" (IJCAI Workshop 2005):
  channel search over triangulations and dynamic CDT motivation
  http://graphics.ucmerced.edu/publications/2005_IJCAI_Kallmann.pdf

Inference note:

- The staged rollout order above is an engineering inference from those
  sources plus the repo's current substrate. It is not claimed as a direct
  recommendation from any one paper.
