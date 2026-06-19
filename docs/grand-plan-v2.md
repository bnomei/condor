# Grand Plan v2

Condor has finished the previous public-readiness chain and the first broader
roadmap wave: community atlas, Condor Lab, prepared-grid foundation, MAPF
foundation, dynamic navmesh foundation, and the benchmark progress tracker.

The next phase should not continue the old queue by inertia. It should turn the
current foundations into benchmark-comparable capability and make the project
easier to inspect.

## Current Position

Stable public surfaces now cover the main single-agent lanes:

- static grid search through A*/BFS
- weighted grid search through Dijkstra
- any-angle grid paths through Anya
- exact polygonal scenes through VisibilityGraph
- exact navmesh routing through TRA*

The important remaining surfaces are early by design:

- prepared grids have a neutral contract, a pass-through baseline, and HPA* as
  the first concrete consumer, but not broad acceleration coverage
- MAPF has a model, validator, and bounded fixed-order starter planner, but not
  CBS, ECBS, third-party benchmark import, or complete solver coverage
- dynamic navmesh updates cover known cell and portal availability changes with
  rebuild-backed prepared queries, not incremental repair, tactical routing, or
  local steering
- the benchmark tracker is a static transparency catalog, not a runner,
  submission system, hosted service, or leaderboard

## Direction

The long-term shape remains:

1. benchmark authority
2. reference implementation library
3. interactive pathfinding lab

The project should prefer work that improves datasets, evaluation, inspection,
and major problem families. Avoid another wave of narrow algorithm descendants
unless the benchmark and inspection surfaces can explain why the descendant
matters.

## Next Wave Candidates

### 1. Benchmark Authority v1

Move beyond metadata and local derived packs toward stronger benchmark
execution and comparison.

Useful slices:

- close explicit scorecard gaps
- keep artifact paths and docs consistent
- define scenario-pack and report-schema expectations for the next wave
- broaden atlas families with careful provenance and size discipline
- add comparison summaries that can evolve toward standings

### 2. Condor Lab v2

Move Condor Lab beyond read-only catalog browsing.

Useful slices:

- trace playback for existing capture artifacts
- benchmark diff inspection
- path and corridor views for grid, polygonal, and navmesh outputs
- section-specific commands for regenerating evidence
- later graphical or WASM inspection only after the terminal workflow proves
  the data model

### 3. Prepared-Grid Acceleration

Turn the prepared-grid contract into a real acceleration lane.

Good first descendants:

- subgoal graph foundation
- database-backed or compressed path database research packet
- broader hierarchical evidence over atlas-sized maps

### 4. MAPF v1

Move from starter planner to a real MAPF solving lane.

Good first descendants:

- CBS baseline over the current validation model
- ECBS or ICBS only after CBS evidence is clear
- MAPF fixture import shape before claiming Moving AI MAPF parity

### 5. Dynamic And Tactical Navmesh

Extend the current dynamic navmesh foundation only where the use case is visible
in benchmarks or lab inspection.

Useful slices:

- incremental repair research
- tactical costs or threat fields
- off-mesh links and corridor maintenance
- local steering as a separate adjacent layer, not hidden inside shortest-path
  search

## Immediate Starts

The best first move is to close the low-risk public evidence gap:

1. add a `ContinuousShortestPathMap` repeated-query capture artifact
2. update scorecard, tracker, stability matrix, and README references
3. keep the row capture-only unless the lane gets Criterion-backed benchmark
   coverage

After that, rerank between benchmark authority v1 and Condor Lab v2 before
opening another algorithm-heavy branch.
