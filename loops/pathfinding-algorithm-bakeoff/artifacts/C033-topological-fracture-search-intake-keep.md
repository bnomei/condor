# C033 Topological Fracture Search Intake -- Keep

Date: 2026-03-11
Loop: `pathfinding-algorithm-bakeoff`
Cycle: `C033`
Recommendation: `keep`
Source: `docs/exp-algo.md`

## Question

How should the user-authored Topological Fracture Search (TFS) design affect the
current program and bakeoff backlog?

## What was reviewed

- `docs/exp-algo.md`
- `docs/pathfinding-program.md`
- `loops/pathfinding-algorithm-bakeoff/ledger.md`

## Assessment

TFS is not another near-term grid specialist in the current portfolio.
It is a different problem-model branch:

- exact continuous shortest path in `R^2`
- static polygonal obstacles, point agent after Minkowski inflation
- explicit memory pressure against area grids and full visibility-graph precompute
- localized dynamic-update ambition

The core mechanism is promising and coherent:

- start from the straight `S -> G` taut path
- detect the first colliding polygon
- fracture the search into clockwise and counter-clockwise hull constraints
- pull each branch taut with string-pulling/funnel-style geometry
- explore by exact path length in a priority queue

That makes TFS a good research intake, but not a ready implementation packet
under the current `condor` contract.

## Why it is deferred

The repo's current frozen portfolio is still centered on discrete grid contracts
with manifest-backed scenario packs, grid correctness fixtures, and grid
benchmark reports. TFS needs new foundations first:

- a continuous polygonal environment model
- polygon-scene corpus and manifest rules
- exact Euclidean correctness oracles
- benchmark slices for sparse macro-obstacle scenes and fracture-heavy failures
- supporting geometry infrastructure such as segment-obstacle queries and BVH use

Without those foundations, a `topological-fracture-search-v0` implementation
spec would not be bounded and would blur algorithm work with corpus, oracle,
and contract design.

## Keep decision

Keep TFS as a deferred branch in the grand plan.

- Do not emit an implementation spec yet.
- Keep the next grid-facing cycle on weighted fixture and benchmark selection.
- Queue a future continuous-polygonal foundation selection cycle before any TFS
  implementation packet.

## Promotion guidance

If the project chooses to promote this branch later, the first emitted packet
should be a foundation packet such as `continuous-polygonal-foundation-v0`,
not `topological-fracture-search-v0` directly.

That foundation packet should freeze:

- polygon obstacle and query APIs
- continuous-scene corpus shape
- exact optimality oracle policy
- benchmark/report semantics for Euclidean paths

