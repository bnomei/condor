# Grand Plan v0

This document captures the next program wave for `condor` after the first
exact navmesh lane opened with `Polyanya`.

## Status

`navmesh-exact-mesh-adapter-v0` plus the six planned post-adapter packets are
now implemented on `main`.

Use `grand-plan-integration/C002` to choose the next bounded wave from the
updated baseline. The current likely follow-on candidates surfaced in
`specs/index.md` are `channel-search-family-v0`, `d-star-lite-v0`, and
`lazy-theta-star-v0`.

The governing direction stays the same:

- comparative pathfinding lab first
- reusable reference library second
- interactive lab later

That means the next wave should strengthen corpus authority, reusable
preprocess/stateful contracts, and benchmark/report honesty before it broadens
into more headline algorithm families.

## Immediate prerequisite

The repo already has one emitted packet that still comes first:

0. `navmesh-exact-mesh-adapter-v0`

Why:

- the first `Polyanya` wave proved that exact navmesh adapter logic should not
  stay hidden inside one algorithm
- the practical navmesh lane should build on that reusable substrate instead of
  bypassing it

## Active roadmap

After the adapter packet, the next six planned packets are:

1. `benchmark-atlas-foundation-v0`
2. `grid-reachability-island-index-v0`
3. `any-angle-grid-foundation-v0`
4. `practical-navmesh-foundation-v0`
5. `dynamic-replanning-foundation-v0`
6. `hierarchical-grid-foundation-v0`

## Why this order

### 1. Benchmark atlas foundation

This is the highest-leverage packet because every later algorithm claim depends
on better corpora and a wider report pipeline.

The packet should:

- ingest Moving AI grid source material with explicit provenance
- freeze small Condor-owned canonical subsets
- stay honest about the current movement-model gap: raw Moving AI octile
  scenarios must not be treated as 4-way benchmark truth
- widen the benchmark/report flow so atlas-backed packs and the first navmesh
  benchmark pack fit the same control plane

### 2. Grid reachability / island detection

This is the cheapest immediate performance/correctness improvement on the
current grid contract.

The packet should:

- add a reusable connected-component index for the existing 4-way grid
- preserve the current binary `found` / `not_found` result contract
- improve no-path behavior without forcing fixture or API redesign

### 3. Any-angle grid lane

This is the first major grid capability gap.

The packet should start with:

- a dedicated any-angle grid contract
- `ThetaStar` as the first concrete implementation

It should not mutate the existing one-shot 4-way `Pathfinder` contract. The
polygonal lane already proves the repo can support a separate float-cost path
surface cleanly.

### 4. Practical navmesh foundation

This lane should follow the repo's existing navmesh order:

1. exact adapter extraction
2. corridor and funnel infrastructure
3. later practical families such as Channel Search / TA* / TRA*

That means the first new practical packet is not `TRA*`. It is shared
corridor/funnel substrate that later practical families and exact families can
reuse.

### 5. Dynamic replanning foundation

This should open a stateful grid lane, not overload the current stateless
one-shot trait.

The first bounded packet should:

- introduce a stateful replanning contract
- land `LifelongPlanningAStar` first
- add update-trace fixtures and report surfaces

`DStarLite` should follow on the same contract. `Field D*` stays deferred until
the repo has a richer float/interpolated movement surface.

### 6. Hierarchical grid foundation

This is the scale lane.

It should:

- use a preprocess/query contract instead of the current one-shot grid trait
- land single-level `HPA*` first
- rely on atlas-backed larger maps, not the current tiny frozen synthetic pack

## Explicit defers

The following categories stay intentionally deferred in this wave:

7. interactive visual lab
8. MAPF

Why:

- both are real expansion paths
- both would widen the problem model and the repo surface area materially
- neither should dilute the current focus on benchmark authority, reusable
  contracts, and first-class single-agent comparisons

## Tavily-backed research basis

The planning above is grounded in Tavily research captured on 2026-03-14 and
distilled into the emitted specs. Primary references used for this wave:

- Moving AI 2D benchmark overview:
  `https://www.movingai.com/benchmarks/grids.html`
- Moving AI map and scenario formats:
  `https://www.movingai.com/benchmarks/formats.html`
- Theta*:
  `http://idm-lab.org/bib/abstracts/papers/aaai07a.pdf`
- Lazy Theta*:
  `http://idm-lab.org/bib/abstracts/papers/socs10a.pdf`
- Anya:
  `https://harabor.net/data/papers/hgoa-oaapip-16.pdf`
- Polyanya and relative positioning versus TA* / TRA*:
  `https://www.ijcai.org/proceedings/2017/0070.pdf`
- D* Lite:
  `https://aaai.org/papers/00476-aaai02-072-d-lite/`
- Lifelong Planning A*:
  `https://www.semanticscholar.org/paper/Lifelong-Planning-A-Koenig-Likhachev/e4481d5f8a3a06caafa1a8eebb4cfacb66ad6004`
- HPA*:
  `https://www.semanticscholar.org/paper/Near-Optimal-Hierarchical-Path-Finding-Botea-M%C3%BCller/b0f0432ba69e4d730b93a75e3d19c8e9d811efac`
- HPA* enhancement / implementation guidance:
  `https://skatgame.net/mburo/ps/hpaenh.pdf`
- Connected-component reachability guidance:
  `https://arongranberg.com/astar/documentation/stable/usingnodes.html`

## Control-plane impact

This roadmap is carried forward through:

- `loops/grand-plan-integration/`
- `specs/benchmark-atlas-foundation-v0/`
- `specs/grid-reachability-island-index-v0/`
- `specs/any-angle-grid-foundation-v0/`
- `specs/practical-navmesh-foundation-v0/`
- `specs/dynamic-replanning-foundation-v0/`
- `specs/hierarchical-grid-foundation-v0/`
