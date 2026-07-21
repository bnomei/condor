# Pathfinding Program (Rust)

This document is the governing program overview for `condor`.
It turns the project from a loose idea into a loop-driven program that uses
`subagent-orchestrator` plus `make-loop` as the control plane.

The core intent is not merely to "implement a pathfinder."
The intent is to build a pathfinding library that improves by running explicit
exploration loops over algorithms, map corpora, correctness oracles, benchmark
harnesses, and data layouts, then promoting bounded findings into specs and
code.

`SuperEcon` and `Econ Excavator` do not exist anywhere locally yet, so this
document treats that intent as an excavation-first operating mode:
search the design space broadly, keep only what produces reusable signal, and
let loops decide when something is concrete enough to promote.

## 1. Program North Star

Build a benchmarkable pathfinding library that can answer:

- Which algorithm wins on which class of maps?
- Which map families expose useful differences instead of benchmark noise?
- Which storage layouts and API boundaries survive repeated optimization?
- Which improvements are real, reusable, and worth keeping?

The base problem stays simple:

```text
input: grid or map + start + goal + movement/cost model
engine: pathfinding algorithm
output: path + cost + search stats
```

## 2. Why This Project Fits Loop-Driven Work

This repo is well suited to iterative exploration because it has:

- Deterministic inputs and outputs
- Clear correctness gates
- Comparable performance metrics
- Many valid algorithm families
- Many low-level optimization surfaces
- Natural room for keep/revert decisions instead of one-shot "done"

That means the right default artifact is a loop, not a spec, until a finding
becomes bounded enough to implement cleanly.

## 3. Control Plane

This project should be run with a durable orchestration model:

- `loops/` holds exploratory and proof work
- `specs/` holds bounded implementation work emitted by loops
- `docs/` holds vision, policy, and cross-loop context

Role split:

- `mayor`: decides what is ready, reserves scopes, and dispatches work
- `loop-runner`: advances exactly one bounded loop cycle
- `worker`: lands one bounded spec task
- `validator`: checks explicit criteria with evidence

Rules:

- Do not treat chat or logs as the source of truth.
- Keep loop state in `charter.md`, `ledger.md`, `state.json`, and `results.jsonl`.
- Emit a spec when a loop discovers a bounded change packet.
- Keep proof work serialized when it needs stable benchmark conditions.

## 4. Program Lanes

The project should stay open across several axes at once.

### 4.1 Algorithms

Candidate families include:

- BFS for simple unweighted baselines
- Dijkstra for weighted terrain
- A* with multiple heuristics
- Bidirectional search
- Jump Point Search for uniform-cost grids
- Rectangular symmetry reduction for 4-way room/corridor grids
- Theta* / Lazy Theta* / Anya for any-angle grids
- Lifelong Planning A* / D* Lite / Field D* for dynamic replanning
- Visibility-graph search for exact sparse polygonal scenes
- Continuous Dijkstra / shortest-path maps for repeated exact polygonal queries
- Polyanya for exact online navigation-mesh search
- Channel Search / TA* / TRA* families for pragmatic navigation-mesh tradeoffs
- Topological Fracture Search for exact continuous polygonal scenes under tight memory budgets
- HPA* and related hierarchical pathfinding for large worlds

### 4.2 Problem Models

The library should eventually support comparing:

- 4-way movement
- 8-way movement
- uniform-cost maps
- weighted terrain
- exact continuous polygonal scenes in Euclidean space
- static obstacles
- dynamic or partially changing obstacles

### 4.3 Data Representation

Likely experimental surfaces:

- flat contiguous cell buffers
- bit-packed occupancy
- chunked regions
- sparse or graph-derived views
- cache-aware supporting data structures

### 4.4 Map Corpora

The benchmark story should not depend on one synthetic map shape.
The project needs multiple map families with explicit provenance.

The current frozen `v0` packs are grid-first.
If the project promotes continuous algorithms such as TFS, it should add a
separate polygon-scene corpus instead of mixing continuous scenes into the
grid scenario pack.
The next corpus jump should come from atlas-backed external sources that are
normalized into Condor-owned canonical subsets instead of pulled in as raw
opaque dumps.

### 4.5 Correctness and Benchmark Evaluation

The system needs a stable way to judge correctness, performance, and whether a
candidate change should be kept or reverted.

### 4.6 Research Intake

Current external research intake:

- `docs/exp-algo.md`: user-authored Topological Fracture Search (TFS) concept
- `docs/continuous-competitor-portfolio-v0.md`: Tavily-backed continuous
  competitor slate and staged rollout guidance
- `docs/grand-plan-v0.md`: Tavily-backed next-wave roadmap for benchmark atlas
  work, reachability, any-angle grids, practical navmesh foundations, dynamic
  replanning, and hierarchical grids

Current decision:

- keep TFS in the long-range portfolio
- do not treat it as a ready grid-algorithm packet
- do not treat it as the only continuous family worth implementing
- require a continuous polygonal foundation before any implementation spec
- `continuous-polygonal-foundation-v0` is now implemented as the first bounded
  packet for opening that lane
- `polygon-scene-pack-expansion-v0` is now implemented as the packet that
  widened the deterministic continuous evaluator from three scenes to six
- `visibility-graph-v0` is now implemented as the canonical exact polygonal
  baseline on the current contract, after which TFS can be judged more
  honestly
- `topological-fracture-search-v0` is now implemented on that same contract,
- `continuous-algorithm-comparison-benchmark-v0` is now implemented, so the
  continuous lane has its first canonical benchmark/report wave for the exact
  polygonal pair
- `continuous-shortest-path-map-v0` is now implemented, so the repeated-query
  exact lane is open on the raw polygon-scene substrate
- `navmesh-foundation-v0` is now implemented, so the deterministic manual
  navmesh substrate exists
- `navmesh-exact-search-contract-v0` is now implemented, so the reusable
  exact navmesh search/evaluator surface exists
- `polyanya-v0` is now implemented, so the first exact online navmesh lane is
  open on the reusable exact navmesh surface
- `navmesh-exact-mesh-adapter-v0` is now implemented, so the exact navmesh
  lane has its reusable portal-subsegment mesh-adapter surface
- the emitted post-adapter governing program wave is now also landed on the
  live repo state, including the practical-navmesh descendants and
  `field-d-star-v0`
- there is no next bounded packet ready from this lane today; the surviving
  post-`FieldDStar` replanning and post-cost-aware practical-navmesh branches
  remain family-level buckets until a fresh rerank narrows one concrete
  descendant honestly

### 4.7 Continuous Competitor Rollout

The continuous lane now has a concrete staged portfolio instead of a single
research intake.

Primary reference doc:

- `docs/continuous-competitor-portfolio-v0.md`

Primary staged competitors against TFS:

- `VisibilityGraph`: first exact sparse-scene baseline and easiest
  apples-to-apples comparator on the current polygon-scene contract
- `ContinuousDijkstra` / `ShortestPathMap`: exact repeated-query family for
  static scenes
- `Polyanya`: exact online navmesh family once triangulation/navmesh support
  exists
- `Channel Search` / `TA*` / `TRA*`: pragmatic navmesh family once the repo
  wants approximation/preprocessing tradeoff comparisons

Recommended order:

1. `visibility-graph-v0` (implemented)
2. `topological-fracture-search-v0` (implemented)
3. `continuous-algorithm-comparison-benchmark-v0` (implemented)
4. `continuous-shortest-path-map-v0` (implemented)
5. `navmesh-foundation-v0` (implemented)
6. `navmesh-exact-search-contract-v0` (implemented)
7. `polyanya-v0` (implemented)
8. `navmesh-exact-mesh-adapter-v0` (implemented)
9. `channel-search-v0` / `ta-star-v0` / `tra-star-v0` (implemented)
10. later practical-navmesh or replanning descendants should come only from a
    fresh rerank on the live repo state, not by replaying the old emitted queue

## 5. Exploration Economics

The excavation-first operating mode needs an explicit selection rule.

Before starting a new cycle, score the candidate work on:

- `information_gain`: how much the result will teach us if it works or fails
- `benchmark_leverage`: how many future comparisons benefit from this work
- `implementation_cost`: time and surface area required
- `evaluator_readiness`: whether we can judge the result cleanly today
- `reusability`: whether the output helps multiple later loops
- `invalidation_risk`: how likely the result is to be thrown away soon

Prefer cycles that are:

- high information gain
- high benchmark leverage
- low to moderate implementation cost
- judged by an already-runnable evaluator

That favors early investment in corpus design and evaluator quality before deep
algorithm proliferation.

## 6. Active Loop Portfolio

The program should start with four lanes.

### 6.1 `map-corpus-excavation`

Purpose:

- define canonical map families
- define fixture metadata and provenance rules
- decide what synthetic, structured, and derived maps belong in the repo

Primary questions:

- what families should be required before algorithm comparisons mean anything?
- what should be checked in directly versus derived from external data?
- how should maps encode movement and cost semantics?

### 6.2 `correctness-oracle-matrix`

Purpose:

- define the correctness fixtures and oracle policy
- decide which problem variants can be judged exactly
- keep the project honest while algorithms evolve

Primary questions:

- what does "correct" mean for each problem class?
- which fixtures need exact optimal cost assertions?
- where do we need exhaustive or reference-based checks?

### 6.3 `benchmark-harness-foundation`

Purpose:

- define the benchmark result schema
- separate micro, corpus, and stress benchmarking
- make candidate-versus-baseline comparisons reproducible

Primary questions:

- which metrics are mandatory for every benchmark run?
- what artifacts are needed to compare two candidates fairly?
- how do we prevent harness noise from becoming fake progress?

### 6.4 `pathfinding-algorithm-bakeoff`

Purpose:

- compare algorithms under one stable request/result contract
- establish BFS as the initial baseline
- promote bounded algorithm additions into specs when the comparison harness is ready

Primary questions:

- when is a new algorithm ready to land as a spec?
- which algorithm wins on which map family?
- when do we need storage or API changes instead of another algorithm?

### 6.5 `grand-plan-integration`

Purpose:

- record the next-wave ordering after the first exact navmesh lane opened
- keep the roadmap grounded in Tavily-backed research plus repo discovery
- emit bounded specs instead of letting the suggestion docs become a shadow
  backlog

Primary questions:

- which packet comes immediately after `navmesh-exact-mesh-adapter-v0`?
- which future lanes need new public contracts rather than another algorithm
  entry?
- which categories should stay explicitly deferred in this wave?

## 7. Map Corpus Strategy

Map definition needs to be treated as first-class project work, not incidental
test data.

Current artifact:

- `docs/map-corpus-v0.md` freezes the initial taxonomy and provenance rules
- `docs/weighted-corpus-v0.md` freezes the first weighted-corpus expansion
  direction now that the repo has a measurable weighted algorithm lane

See also:

- `docs/map-corpus-v0.md` for the current `v0` taxonomy and manifest direction
- `docs/weighted-corpus-v0.md` for the first weighted starter-family shortlist

### 7.1 Tiered corpus model

Use at least these families:

- `tier-0-toy`: tiny hand-authored maps for tests and debugging
- `tier-1-synthetic`: generated obstacle fields, choke points, rooms/corridors, mazes
- `tier-2-structured`: city-block, warehouse, campus, and street-grid style maps
- `tier-3-terrain-derived`: weighted maps derived from elevation, slope, or land-cover style inputs
- `tier-4-adversarial`: maps designed to trick heuristics, create dead ends, or expose worst cases

### 7.2 Source policy

Start small and normalized:

- check in tiny hand-authored fixtures directly
- check in deterministic generated fixtures or their seeds
- do not pull large raw external datasets into the core repo until the corpus loop defines provenance, license, size, and refresh rules
- when using derived sources later, prefer normalized fixtures and manifests over raw dumps

### 7.3 Map manifest fields

Every benchmarkable map should eventually have fields like:

- `map_id`
- `family`
- `dimensions`
- `movement_model`
- `cost_model`
- `seed_or_source`
- `obstacle_ratio`
- `tags`
- `notes`

For correctness fixtures, also capture:

- expected reachability
- expected optimal cost when practical

## 8. Correctness and Benchmark Policy

Correctness must stay ahead of performance work.

Current correctness artifact:

- `docs/correctness-oracle-v0.md` defines the `v0` oracle levels, tie policy, and starter fixture classes

Current benchmark artifact:

- `docs/benchmark-harness-v0.md` defines the `v0` benchmark slices, mandatory metrics, and baseline-capture policy

### 8.1 Correctness gates

Each algorithm run should be judged on:

- whether the returned path is valid
- whether the returned path cost is optimal for oracle-sized fixtures
- whether no-path cases are reported correctly
- whether stats semantics stay stable enough to compare across algorithms

### 8.2 Benchmark measures

Each benchmark run should aim to capture:

- runtime
- visited nodes
- path cost
- allocations where feasible
- memory footprint where feasible
- derived throughput such as cells processed per second

### 8.3 Benchmark slices

Keep slices separate:

- micro: tiny correctness fixtures and hot-path checks
- corpus: representative benchmark maps
- stress: large or adversarial maps

Do not let correctness fixtures and performance fixtures collapse into the same
set without a clear reason.

## 9. Loop-to-Spec Promotion Rules

Emit a spec when a loop produces bounded work such as:

- implementing one concrete algorithm behind the existing request/result contract
- defining a stable fixture manifest format
- adding a correctness oracle implementation packet
- adding a benchmark report schema
- refactoring grid storage behind a stable API boundary
- adding a bounded ingestion pipeline for one derived map source
- adding a continuous polygonal environment foundation behind a stable API boundary

Stay in loops when:

- the evaluator is still changing
- map families are still being discovered
- a candidate needs keep/revert evidence instead of a fixed definition of done

## 10. Rollout

The original bootstrap wave is now complete.

The current next wave should be:

0. `navmesh-exact-mesh-adapter-v0`
1. `benchmark-atlas-foundation-v0`
2. `grid-reachability-island-index-v0`
3. `any-angle-grid-foundation-v0`
4. `practical-navmesh-foundation-v0`
5. `dynamic-replanning-foundation-v0`
6. `hierarchical-grid-foundation-v0`

Why this order:

- the adapter packet is already emitted and remains the immediate bounded
  navmesh prerequisite
- benchmark atlas work raises the authority of every later claim
- reachability is the cheapest low-risk improvement on the current 4-way grid
- any-angle work needs a new sibling contract and should start with
  `ThetaStar`
- practical navmesh work should begin with corridor/funnel substrate before
  Channel Search / TA* / TRA*
- dynamic replanning and hierarchy both need preprocess/stateful public
  surfaces instead of another one-shot algorithm entry

What stays deferred in this wave:

- interactive visual lab
- MAPF
- crowd/local-avoidance work
- broad leaderboard UI beyond canonical report artifacts

## 11. Mature End State

A mature version of this project could include:

- multiple competing algorithms behind one public contract
- canonical map corpora with provenance and metadata
- stable correctness oracles and benchmark reports
- alternative storage layouts and movement models
- optional visualization and tooling once the benchmark core is solid

The important point is that maturity should come from repeatable loop evidence,
not from one large up-front design.
