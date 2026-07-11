# Cross-surface hybrids: shared kernels, exact supervisors, and representation portfolios

## Decision summary

The eight surface-specific proposals point at the same small set of expensive
operations from different directions:

- discover and index geometric boundaries;
- answer segment-legality and point-location questions;
- maintain dense labels and generation-stamped frontiers;
- obtain a cheap feasible path, then prove that no cheaper path exists;
- compress a domain into portals, separators, intervals, or windows;
- decide whether preprocessing, reuse, repair, or a cold search is cheapest.

Implementing those ideas independently would produce several almost-identical
geometry policies, heaps, scratch buffers, feature extractors, and dispatch
rules. That is both wasted work and a correctness risk. The best research
program is therefore not an inheritance hierarchy of universal pathfinders. It
is a small set of crate-private kernels with explicit semantic adapters, plus
cross-representation experiments that remain behind independent exact oracles.

The ranked crossovers are:

| Rank | Crossover | Surfaces | Main bet | Recommendation |
| ---: | --- | --- | --- | --- |
| 1 | Exact incumbent/proof supervisor | any-angle, polygon, navmesh, grid restart/repair | cheap incumbent shrinks an exact search without controlling correctness | Build first after each surface has an oracle |
| 2 | Prepared planar geometry substrate | any-angle, polygon, fixed-source polygon, navmesh | one indexed boundary kernel removes repeated quadratic scans and semantic drift | Build in layers, with separate domain adapters |
| 3 | Representation-lifting exact portfolio | grid, any-angle, polygon, navmesh | some inputs are much easier after an exact conversion to another representation | Prototype on rectilinear uniform maps and convex decompositions |
| 4 | Revisioned dependency certificates | dynamic grid, interpolated repair, dynamic navmesh, repeated queries | reuse can be certified from the primitives a result actually depends on | Add after immutable geometry IDs exist |
| 5 | Separator/window hierarchy with exact local discharge | all static surfaces, then dynamic variants | the same portal skeleton can host integer, Euclidean, and interpolated local solvers | High-value ambitious branch |
| 6 | Batched terminal-overlay engine | weighted grids, fixed-source polygon, prepared navmesh, any-angle | many goals can share one lower-bound traversal and terminal tests | Build when single-query prepared kernels are stable |
| 7 | Typed monotone-search workspace | every exact graph-like engine | shared epoch arrays, queues, and diagnostics lower implementation tax | Extract only after two proven clients |
| 8 | Evidence-trained lifecycle dispatch | every surface | choose cold, prepared, reused, repaired, or converted execution with bounded regret | Last integration step, not an early framework |

Ranks 1 and 2 should shape the first implementation wave. Rank 3 is the best
contrarian experiment: instead of inventing one more solver inside each public
surface, prove when a problem can be losslessly lifted into a representation
where another exact engine is already strong. Rank 5 is the most promising
long-range architecture. Ranks 7 and 8 are intentionally late; premature
generic infrastructure would obscure which experiments actually win.

This document is derived only from this repository's source, fixtures, tests,
checked-in benchmark artifacts, and the other `docs/sol` proposals. No web
research is used.

## Correctness boundary: share machinery, never silently share semantics

Condor currently has at least four distinct path contracts:

| Domain | State/endpoint model | Objective | Legality authority |
| --- | --- | --- | --- |
| Four-way grid | cell centers at integer `Point` | positive destination-cell `usize` cost | `Grid`, `neighbors4`, and `path_is_walkable` |
| Any-angle grid | integer grid vertices represented as `Point2` | Euclidean polyline length around blocked cell interiors | frozen independent corner/LOS policy proposed in `any-angle-grid.md` |
| Polygon scene | arbitrary finite `Point2` in bounded free space | Euclidean polyline length outside obstacle interiors | `PolygonScene::segment_is_walkable` plus an independent validator |
| Navmesh | arbitrary finite `Point2` inside declared convex cells | Euclidean polyline length with declared portal transitions | `Navmesh::path_is_walkable`, not polygon union alone |

A blocked-cell union can be converted to a polygon scene for some experiments,
but a four-way cell path cannot be equated with a Euclidean path. A navmesh cell
union also does not encode its portal-transition restrictions: adjacent
polygons without a declared portal are not traversable. Weighted cells cannot
be converted to ordinary polygon obstacles without preserving the piecewise
cost field. These are hard boundaries, not implementation details.

Every shared kernel must therefore have this shape:

```text
domain adapter -> canonical primitive IDs and conservative candidates
               -> shared mechanism
               -> domain-owned narrow-phase legality/cost check
               -> domain-owned independent path validation
```

The shared mechanism may omit impossible candidates, but only when the adapter
provides a proof that the omission is conservative. Otherwise it is a broad
phase and must return false positives. It must never return a definitive
walkability answer for a domain whose boundary conventions it does not own.

All exact crossovers have these promotion prerequisites:

1. zero found/no-path, validity, and cost mismatches against the surface's
   independent oracle on deterministic, exhaustive-tiny, and seeded generated
   corpora;
2. scale-aware floating comparison for Euclidean costs and exact checked or
   saturating integer comparison for grid costs;
3. conversion and preprocessing time included in the workload lane where the
   consumer pays it;
4. deterministic tie ordering and stable scenario manifests;
5. a fallback that is exact for the original representation, not merely for
   the converted representation.

## Rank 1: exact incumbent/proof supervisor

### Cross-surface idea

Several proposals independently pair a fast but uncertified path with an exact
search: Theta*/Lazy Theta* before real Anya, TFS before visibility search, TRA*
before an exact portal search, cached paths before dynamic repair, and bounded
A* before a broad-frontier restart. Make that pattern explicit as a crate-private
supervisor.

The supervisor does not race two complete solvers and take the prettier result.
It has three typed phases:

1. `IncumbentProducer` returns a domain-validated feasible path with upper bound
   `U`, or no incumbent.
2. `ExactProver` explores states with admissible lower bounds and prunes only
   states whose lower bound is not smaller than `U` under the domain numeric
   policy.
3. termination occurs only when the smallest live lower bound cannot beat `U`,
   or when the exact prover independently establishes no path.

The incumbent may improve path shape and runtime, but cannot make an incorrect
answer correct. If it is illegal, non-finite, or its recomputed cost disagrees,
discard it and run the same prover unbounded.

### Repository implementation shape

- Add `src/search_supervisor.rs` with crate-private `UpperBound<C>`,
  `BoundedSearchStats`, and a narrow `Incumbent` record. Do not make a generic
  public solver trait.
- Use separate numeric adapters: `IntegerBoundPolicy` for `usize` and
  `EuclideanBoundPolicy` for `f64`. The latter owns the reviewed relative
  tolerance; no shared `EPSILON = 1e-9` constant.
- Add optional upper-bound entrypoints to the clear engines, rather than
  callbacks in their inner loops:
  - real interval Anya accepts an incumbent from direct LOS, Theta*, or Lazy
    Theta*;
  - indexed lazy visibility A* accepts direct segment or TFS;
  - prepared portal visibility/interval A* accepts direct segment or TRA*;
  - exact D* or LPA* repair accepts the last validated path while retaining its
    own convergence condition.
- Add a common diagnostic vocabulary to each surface's inspection type:
  `incumbent_source`, `incumbent_cost`, `incumbent_valid`,
  `states_pruned_by_upper_bound`, `upper_bound_improvements`,
  `proof_frontier_min_at_exit`, and `prover_ran`.
- Keep result and public stats types unchanged in the first wave. Inspection is
  the research surface.

The supervisor must not abstract successor generation, state dominance, or the
stopping proof. Those remain algorithm-specific.

### Competitors, corpus, metrics, and ablations

Run within each existing fixture family, then add paired discriminator cases:

- any-angle: `fixtures/any_angle_benchmark_pack_v0.toml` plus corner/staircase,
  long detour, misleading Theta*, and open direct-LOS cases;
- polygon: both polygon scene packs, including cases where TFS is exact,
  slightly high, and topologically misleading;
- navmesh: the navmesh benchmark and practical packs, with multiple equal-hop
  corridors and a longer-hop geometric optimum;
- dynamic grid: both replan packs, especially off-path certificates, on-path
  increases, unblocks, and large rewrites.

For every surface compare: exact prover without an incumbent; direct-only
incumbent; current fast solver incumbent; best exact incumbent from a prepared
structure where available; and a deliberately poor legal incumbent. Ablate
incumbent production time included/excluded, bound pruning only, bound-based
goal ordering only, and both together.

Primary metrics are total latency, prover latency, incumbent latency, expanded
states, geometric predicates, percentage pruned by `U`, peak frontier, and
proof overhead when `U` provides no pruning. Report by incumbent quality
`U / optimal_cost`, not only by fixture name.

### Keep/revert gates

Keep the shared supervisor vocabulary and bound plumbing if:

- there are zero correctness mismatches;
- prover-only mode regresses no family median by more than 3%;
- at least two of any-angle, polygon, and navmesh improve full-query geometric
  mean by at least 15%;
- their obstructed/high-branching family p95 improves by at least 20%;
- incumbent validation plus dispatch stays below 8% of total time at the median;
- a useless incumbent causes no family p95 regression above 10%.

Keep an individual incumbent only if it cuts exact prover expansions by at
least 25% and end-to-end runtime by at least 10% in its declared slice. Revert
bound-based ordering separately if pruning alone wins. A solver that returns
the incumbent without completing the proof belongs only in an explicitly
bounded API.

### Documents augmented

This turns candidate 3 in `exact-polygonal-scene.md`, candidate 3 in
`exact-navmesh-routing.md`, candidate 3/5 in `any-angle-grid.md`, and cached-path
fast paths in both replanning documents into one measured pattern without
merging their proofs.

## Rank 2: prepared planar geometry substrate

### Cross-surface idea

`VisibilityGraph` and `ContinuousShortestPathMap` rebuild pairwise visibility;
polygon proposals need an indexed segment kernel; any-angle proposals need an
obstacle-union corner oracle and run scanning; navmesh proposals need point
location, boundary/portal indexing, and portal-corner visibility. Build one
immutable substrate for *candidate generation and canonical identity*.

The substrate stores:

- canonical point and segment IDs with source-domain provenance;
- axis-aligned bounding boxes and deterministic spatial bins/BVH nodes;
- connected-component IDs where the adapter can prove them;
- reusable query scratch with epoch-stamped candidate sets;
- exact integer orientation when coordinates are integral;
- finite-`f64` orientation/intersection routed through one reviewed numeric
  policy when they are not;
- counters for broad-phase candidates, narrow-phase tests, bin/BVH visits, and
  scratch growth.

It does not expose `segment_is_walkable`. Adapters expose methods such as
`candidate_blocking_edges(segment)` and then call the original domain's
narrow-phase policy. The any-angle adapter additionally owns blocked-corner
pinch semantics. The navmesh adapter additionally owns portal transitions.

### Repository implementation shape

1. Add `src/geometry/` with `mod.rs`, `numeric.rs`, `primitive.rs`,
   `spatial_index.rs`, and `workspace.rs`; keep the module crate-private.
2. Add adapters only when a client is ready:
   - `src/polygonal/prepared_geometry.rs` for obstacle edges, reflex/tangent
     candidates, point-in-polygon broad phase, and immutable scene validation;
   - `src/any_angle/prepared_geometry.rs` for maximal blocked-cell boundary
     extraction, relevant union corners, row runs, and integer LOS candidates;
   - `src/navmesh/prepared_geometry.rs` for cell edges, portal IDs, endpoint
     incidence, and point-location candidates.
3. Make `VisibilityGraph` and `ContinuousShortestPathMap` consume the same
   polygon adapter so their static visibility edges cannot drift.
4. Let the prepared any-angle visibility oracle and true interval Anya share
   union-corner extraction and row-run storage, not successor logic.
5. Extend `StaticPreparedNavmesh` or its exact successor with the navmesh
   geometry index. Preserve duplicate directed portals as distinct stable IDs;
   the present first-portal `BTreeMap` policy is not sufficient for exact
   routing.
6. Add build diagnostics and `estimated_bytes` to prepared structures without
   changing existing query traits until a concrete consumer needs it.

Do not start by replacing all current predicates. First run old and new paths
in differential mode, with the new index allowed only to over-return
candidates. Promote pruning one predicate family at a time.

### Competitors, corpus, metrics, and ablations

Competitors are current brute-force predicate loops; per-surface candidate
implementations with private indexes; and the shared substrate. Use all three
continuous/navmesh fixture families plus generated scale ladders with boundary
edge counts `16, 64, 256, 1_024, 4_096`, controlled spatial clustering, long
segments, grazing segments, collinear overlaps, shared vertices, narrow slits,
and duplicate portals. For any-angle use grids from `64^2` through `2048^2`
while varying blocked cells and obstacle-union corner count independently.

Ablate uniform bins versus BVH, structure-of-arrays versus array-of-structures,
canonicalization on/off, precomputed component IDs, query workspace reuse, and
integer fast path. Measure build time, warm/cold predicate latency, candidates
per query, narrow-phase tests, bytes per primitive, scratch allocations, point
location time, and end-to-end solver impact.

### Keep/revert gates

- Zero false negatives in at least ten million seeded segment/candidate
  comparisons per adapter; any false negative is immediate revert.
- Zero end-to-end oracle mismatches on every deterministic and generated case.
- Shared substrate within 5% of the fastest private index on every supported
  adapter's geometric mean and at least 20% faster than brute force at 256 or
  more primitives.
- At least 25% end-to-end improvement for two distinct solver surfaces at 256
  or more primitives.
- Build memory no more than 32 bytes per indexed source primitive beyond the
  canonical primitive arrays, unless a measured variant buys at least another
  20% query improvement.
- Tiny scenes below 32 primitives regress by no more than 10%; otherwise retain
  a linear-scan cutoff.

If a common spatial index loses to a private shape-specific index by more than
10%, keep shared primitive IDs, numeric policy, workspaces, and diagnostics but
allow the adapter to own its index.

### Documents augmented

This unifies the shared prerequisite in `exact-polygonal-scene.md`, candidate 1
in `repeated-polygonal-fixed-source.md`, candidate 0/2/3 kernels in
`any-angle-grid.md`, and the point-location/visibility work in
`exact-navmesh-routing.md`.

## Rank 3: representation-lifting exact portfolio

### Wild idea

Some inputs are pathological only in their current representation. Before
inventing another specialized search, losslessly convert them and use an exact
engine from a neighboring surface.

The first three lifts are deliberately narrow:

1. **Uniform blocked grid -> rectilinear free-space boundary.** Extract maximal
   obstacle-union boundaries and use the exact corner-visibility or interval
   engine for Euclidean any-angle queries. This is not a replacement for
   four-way A*: it is a second objective exposed only through the any-angle
   contract.
2. **Polygon scene -> convex-cell navmesh.** Build a deterministic convex
   decomposition with explicit portals, then compare exact portal interval
   search against lazy visibility A*. The conversion is exact only when the
   cell union equals polygonal free space and every shared traversable boundary
   has the correct portal.
3. **Navmesh -> constrained polygonal domain.** For small meshes, create a
   polygonal oracle over the cell union *plus portal barriers*. Undeclared cell
   boundaries remain barriers. This gives an independent exactness oracle and
   may itself win when the mesh has many cells but few exterior/reflex corners.

A later weighted lift may represent constant-cost cells as a piecewise metric
domain and use refracting boundary intervals, but it must not be approximated
as ordinary Euclidean geometry.

### Repository implementation shape

- Add `src/representation/` with private conversion records, each containing a
  forward provenance map, a reverse path validator, build diagnostics, and a
  `ConversionCertificate` describing the exact contract preserved.
- `grid_boundary.rs` consumes `Grid` and emits maximal axis-aligned boundary
  segments and corner provenance. Reuse the any-angle adapter from rank 2.
- `polygon_navmesh.rs` emits `NavmeshCell` and all required `NavmeshPortal`s;
  validation must call both `Navmesh::validate` and a scene-union differential
  validator before search.
- `navmesh_polygon.rs` emits obstacle/barrier geometry and stable portal IDs.
  Because current `PolygonScene` models filled polygon obstacles rather than
  zero-width barriers, the oracle may need a private constrained-scene type;
  do not fake barriers with epsilon-width obstacles.
- Add an experimental `RepresentationPortfolio` only in benches/tests. It
  receives a typed original request and returns through the original result
  validator. No change to `SolverPortfolio`, which is a static public catalog.

### Benchmark design

Create `fixtures/cross_surface_equivalence_pack_v0.toml` with cases represented
in two or three domains and explicit equivalence class:

- rectilinear rooms, combs, staircases, slits, checkerboards, sparse rectangles,
  and large open areas;
- polygon scenes with low reflex count but many convex subdivision cells, and
  the reverse;
- navmeshes with duplicate portals, missing portal barriers, boundary endpoints,
  and multiple cell decompositions of the same free space.

Compare original exact solver, converted exact solver with build included,
converted warm queries, and the clairvoyant lower envelope. Report conversion
time, amortized latency for `Q = 1, 2, 4, 8, 16, 64, 256, 1_024`, memory,
source versus converted complexity, path cost, and validator time. Bin results
by cells, blocked cells, union corners, reflex vertices, navmesh cells, portals,
and decomposition redundancy.

Ablate boundary simplification, decomposition strategy, portal coalescing,
conversion caching, and dispatch feature sets. Always keep an unsimplified
conversion oracle.

### Keep/revert gates

- Zero equivalence-certificate or path/cost mismatches. A missing portal or
  corner-policy mismatch is a converter bug, not benchmark noise.
- Conversion pays back by `Q <= 32` on at least one substantial family and by
  `Q <= 256` on its whole declared workload.
- Warm converted query is at least 1.5x faster than the original exact solver
  geometric mean in that workload, with at least 20% p95 improvement.
- Converted representation memory is at most 2x the original plus 48 bytes per
  emitted primitive.
- A fixed feature rule reaches at least 90% of the oracle conversion wins and
  stays within 15% of the exact clairvoyant lower envelope on held-out cases.

If conversion wins only with build excluded and does not amortize by 256
queries, keep it solely as an oracle/correctness generator.

### Documents augmented

This connects exact any-angle candidate 0/2, polygon candidate 1/2, navmesh
candidate 0/1/2, and the prepared grid/navmesh lanes. It adds an independent
way to falsify claims in those documents rather than merely another in-surface
optimization.

## Rank 4: revisioned dependency certificates

### Cross-surface idea

Dynamic grid proposals cache a path and reason about updated cells. Dynamic
navmesh currently rebuilds prepared state after updates. Prepared polygon and
any-angle structures assume immutability. Generalize reuse around stable
primitive IDs and conservative dependency witnesses.

Each validated result may optionally carry a private certificate:

```text
ResultCertificate {
    geometry_revision,
    objective_revision,
    traversed_primitives,
    proof_dependencies,
    lower_bound_dependencies,
    result_cost,
}
```

`traversed_primitives` proves feasibility. `proof_dependencies` records the
cells, portals, edges, separator summaries, or visibility regions used to prove
optimality. An update can reuse the result only when its change set is
disjoint from every dependency that could invalidate feasibility or lower
bounds, or when a domain-specific monotonicity rule proves safety.

This is stricter than path-only invalidation. An off-path unblock can create a
better route, so it may leave feasibility intact while invalidating optimality.

### Repository implementation shape

- Add crate-private `src/dependency_certificate.rs` with stable ID sets,
  revision pairs, compressed range/bitset storage, and inspection formatting.
- Grid adapters use dense cell IDs. Navmesh uses cell and portal IDs, not cell
  names at query time. Geometry adapters use canonical segment/vertex IDs.
- Add revisions to mutable owners, not immutable public value types:
  replanners, `DynamicNavmeshState`, and future prepared dynamic structures.
- Extend pending update batches to return a typed `ChangeSet` classifying
  blocks/unblocks, cost increases/decreases, cells, portals, and geometry.
- Begin with feasibility-only reuse and exact monotone rules already described
  in `dynamic-grid-replanning.md`. Add optimality dependencies only after exact
  search diagnostics can emit them.
- Never serialize a certificate as a stable public artifact until ID stability
  across builds is specified.

### Benchmark and gates

Add long traces of 1,000 and 10,000 updates with locality radius, repeated
toggle, off-route churn, shortcut openings, distant portal disables, clustered
cost changes, and adversarial changes just outside a path but inside its proof
region. Compare cold rebuild, incremental repair, path-only certificate,
proof-dependency certificate, and an oracle that knows whether the answer
changed.

Measure certificate build time/bytes, invalidation rate, false-reuse count,
false-invalidation regret, update classification time, repair/rebuild work, and
end-to-end trace time. Ablate path dependencies, proof dependencies, separator
dependencies, compressed bitsets, and revision checks.

Keep if zero stale/incorrect reuse occurs; certificate work is below 10% of
trace runtime; total trace time improves at least 25% on off-region churn and
10% geometric mean overall; p95 update latency improves 20%; and certificate
storage stays below 8 bytes per source primitive plus 16 bytes per path point.
If proof dependencies invalidate more than 90% of updates in every family,
retain only feasibility and monotonicity certificates.

### Documents augmented

This strengthens candidate 1/2 in `dynamic-grid-replanning.md`, candidate 4/5
in `interpolated-dynamic-replanning.md`, dynamic prepared-navmesh behavior
adjacent to `exact-navmesh-routing.md`, and lazy promotion/reuse in
`repeated-polygonal-fixed-source.md`.

## Rank 5: separator/window hierarchy with exact local discharge

### Wild idea

Grid portals, navmesh portals, polygon visibility regions, and any-angle row
intervals are all boundary windows through which an optimal path must pass.
Represent a prepared domain as a hierarchy of regions separated by windows,
but let each domain own the exact local transfer function between windows.

- Unweighted/weighted grid regions use exact boundary-to-boundary cell costs.
- Any-angle regions propagate root/interval cones across boundary spans.
- Polygon regions propagate visible tangent intervals or exact corner distances.
- Navmesh regions propagate rooted portal intervals and funnel state.
- Interpolated grids propagate cost functions over cell-edge intervals.

The hierarchy search operates on admissible lower envelopes. When it chooses a
region corridor, an exact local solver discharges every approximation and the
global search continues until its lower bound cannot beat the incumbent. A
single guessed corridor is never sufficient.

### Repository implementation shape

- Add no shared code until two surface prototypes have the same state machine.
  Prototype weighted grid in `src/algorithms/separator_grid.rs` and navmesh in
  `src/navmesh/separator_search.rs`.
- Their prepared records should deliberately use matching concepts:
  `RegionId`, `WindowId`, directed window incidence, lower-bound transfer,
  exact local discharge, and dependency IDs.
- Once both are correct, extract only immutable topology into
  `src/hierarchical/window_graph.rs`. Keep cost functions and dominance in
  domain modules.
- Reuse `HPAStarBuilder`, `TRAStarBuilder`, and prepared-navmesh infrastructure
  as competitors and fixture adapters, not as proof shortcuts.
- A later dynamic version invalidates only regions/windows touched by a
  `ChangeSet` and uses rank 4 certificates.

### Benchmark design and gates

Build paired scale families from 128 through 4096 cells/edges per side where
separator quality is independently controlled: rooms-and-doors, nested rings,
open fields, checkerboards, serpentine corridors, many equal portals, and
updates concentrated within or across regions. Competitors are the strongest
flat exact solver, existing HPA*/TRA* as non-oracle practical baselines, exact
prepared visibility graphs, and the same hierarchy forced to one level.

Measure build time, warm query, region/window expansions, local discharges,
lower-envelope pieces, peak frontier, bytes per primitive, and amortized cost.
Ablate partition scale, one versus multiple corridors, scalar versus interval
lower bounds, eager versus lazy local transfer, and incumbent seeding.

Keep a surface prototype only with zero exactness mismatches, at least 2x warm
query speedup at the largest two scales, no more than 15% regression at the
smallest retained scale, break-even by 128 queries, and prepared memory below
96 bytes per source primitive. Keep shared topology only if each client stays
within 5% of its private prototype. Revert any version whose win disappears
when multiple candidate corridors are required.

### Documents augmented

This combines separator candidates in `static-unweighted-grid.md`,
`weighted-grid.md`, `dynamic-grid-replanning.md`, and
`interpolated-dynamic-replanning.md` with portal interval and topology-first
candidates in all three continuous-domain documents.

## Rank 6: batched terminal-overlay engine

### Cross-surface idea

Repeated fixed-source polygon search currently scans every prepared node for
every goal. Reverse distance fields solve repeated-grid goals. Prepared
navmeshes and any-angle visibility graphs also attach arbitrary endpoints to a
static core. Treat endpoint attachment as a batched overlay problem.

For a batch of goals, generate their visible/reachable terminal candidates in
one spatial traversal, order all terminals by a lower bound, and share the
source-rooted or reverse search until every goal has a certified answer. The
engine may stop work for a goal once its incumbent is no worse than every
remaining terminal lower bound.

### Implementation shape

- First implement `query_batch(&[Point2])` privately beside
  `PreparedContinuousShortestPathMap`; preserve `query(goal)`.
- Store source-rooted predecessor state once and stream terminal candidates
  from the rank 2 geometry index.
- Add analogous benchmark-only batch entrypoints to reverse weighted fields
  and prepared portal/corner graphs.
- Use a shared batch scheduler only after two implementations expose identical
  operations. Do not force `Point` and `Point2` through one public trait.
- Results preserve input order and duplicate goals; invalid goals are reported
  independently.

### Benchmark and gates

Use batches `1, 2, 4, 8, 16, 64, 256, 1_024`, with clustered, dispersed,
duplicate, visible, obstructed, invalid, and unreachable goals. Compare a loop
over single-query APIs, batched candidate generation only, shared search only,
and both. Include end-to-end preprocessing and warm lanes.

Measure throughput, per-goal p50/p95, time to first result, terminal tests,
shared labels settled, peak memory, and fairness across goal order. Shuffle the
same manifest goals to detect order dependence.

Keep if batch 16 is at least 1.5x and batch 256 at least 3x faster than the
single-query loop, every individual result matches, batch 1 regresses no more
than 5%, and extra memory stays under 32 bytes per active goal plus shared
terminal storage. Revert scheduling sophistication if candidate-generation
batching alone captures at least 90% of the win.

### Documents augmented

This extends candidate 4/5/6 in `repeated-polygonal-fixed-source.md`, reverse
fields in `weighted-grid.md`, prepared visibility in `any-angle-grid.md`, and
prepared portal graphs in `exact-navmesh-routing.md`.

## Rank 7: typed monotone-search workspace

### Cross-surface idea

Nearly every proposal asks for some combination of dense labels, parents,
closed/discovered epochs, generation-rejected heap entries, stable total keys,
peak-frontier counters, and allocation-free reset. Extract those mechanics only
after their behavior is proven twice.

### Repository implementation shape

- Start with the index-native weighted Dijkstra core and exact integer dynamic
  replanner because both use `usize`-like monotone labels.
- Extract `src/search_workspace/epoch.rs`, `generation_heap.rs`, and
  `diagnostics.rs`; keep label algebra and keys generic only over small sealed
  crate-private traits.
- A Euclidean client gets a distinct total-order wrapper and numeric policy.
  It must not inherit integer infinity or saturation behavior.
- Parents and state payloads remain client-owned; interval roots, portal
  windows, and grid cells are not the same state.
- Physical clearing on epoch wrap, generation overflow behavior, heap compaction,
  and memory accounting require direct tests.

### Benchmark and gates

Compare private implementation, extracted workspace, fresh allocation, warm
reuse, lazy duplicates, generation rejection, compaction ratios `2, 4, 8`, and
stable tie keys. Use tiny queries to expose abstraction/setup cost and long
repair traces to expose stale physical heaps.

Keep a component only if two clients have zero differential mismatches, each
stays within 3% of its best private implementation, at least one improves 10%
through reuse, no family p95 regresses over 5%, and scratch memory remains
within 10% of private arrays. Otherwise copy the proven tiny component; shared
code is not a goal by itself.

### Documents augmented

This supplies the queue/workspace proposals in all grid documents and the
stable heap/query workspace proposals in the any-angle, polygon, and navmesh
documents.

## Rank 8: evidence-trained lifecycle dispatch

### Cross-surface idea

The existing `SolverPortfolio` is correctly a static recommendation catalog,
not a runtime dispatcher. Preserve that contract. Add a separate experimental
policy that selects a lifecycle action inside a typed surface:

```text
Cold | ReuseWorkspace | Prepare | QueryPrepared | ReuseCertificate |
Repair | Restart | ConvertAndSearch | Batch
```

The policy uses only cheap, deterministic facts available before expensive
work: dimensions, walkable/blocked counts, cost alphabet, boundary/reflex/portal
counts if already prepared, query count hint, update batch shape, endpoint
distance, and existing cache/revision state. It never runs two full exact
solvers merely to choose one.

### Repository implementation shape

- Add `src/experimental_dispatch.rs` only after candidates have comparable
  captures.
- Define typed feature records per surface plus a small common lifecycle
  record. Avoid one sparse map of strings in production code.
- Train policies offline from checked-in CSV/JSON capture rows using fixed
  thresholds or shallow decision tables; commit the policy and its training
  manifest, not an opaque runtime model.
- Add held-out pack IDs and policy version to reports.
- Keep `SolverPortfolio::recommend` unchanged until a candidate is promoted as
  the public recommendation for a whole use case.
- Every dispatched branch validates the same original request/result contract
  and has an exact fallback.

### Benchmark and gates

Create train/validation/test splits by map family, not random query rows from
the same map. Compare fixed current default, best single candidate, fixed
handwritten threshold, learned shallow policy, and exact clairvoyant lower
envelope. Report regret distribution, misdispatch rate, policy overhead,
fallback rate, cache hit rate, break-even prediction error, and worst-family
p95.

Keep only if held-out geometric-mean regret is at most 10% versus the exact
clairvoyant lower envelope, worst-family median regret is at most 20%, policy
overhead is below 2% or 200 ns per decision (whichever is larger), no family
p95 regresses more than 10% versus the best safe fixed default, and a policy
trained without one entire family still chooses an exact branch. Otherwise
publish explicit constructors and break-even tables rather than runtime policy.

### Documents augmented

This joins the portfolio candidates already proposed for static unweighted,
any-angle, dynamic grid, polygon, and interpolated replanning with the promotion
and break-even rules in weighted, fixed-source polygon, and navmesh documents.

## Cross-surface benchmark authority

### New artifacts

Add these only as candidate work lands:

- `fixtures/cross_surface_equivalence_pack_v0.toml`: paired representations and
  conversion certificates;
- `fixtures/geometry_kernel_stress_pack_v0.toml`: primitive-level broad/narrow
  phase cases;
- `fixtures/lifecycle_dispatch_pack_v0.toml`: workload sequences with query and
  update lifetime hints;
- `benches/cross_surface_candidates.rs`: same-process interleaved candidate
  comparisons;
- `examples/capture_cross_surface_report.rs`: stable artifact generation;
- `tests/cross_surface_equivalence_v0.rs`: original/converted differential
  outcomes;
- `tests/geometry_kernel_differential_v0.rs`: exhaustive and seeded candidate
  comparisons;
- `tests/lifecycle_dispatch_v0.rs`: policy exactness and deterministic routing.

Do not overload `benches/baseline.rs` until a candidate is promoted. The
current benchmark capture and scorecard infrastructure should gain optional
fields for build/query split, representation, lifecycle action, memory,
incumbent/proof split, and corpus partition. Missing fields in older artifacts
must remain readable.

### Required competitors

Every cross-surface report must include:

- the current public implementation for the original surface;
- the strongest exact in-surface candidate available at the same commit;
- the independent oracle on cases within its feasible scale;
- the converted or shared-kernel candidate;
- the same candidate with each shared feature disabled;
- cold and warm/prepared lanes where lifecycle differs;
- the clairvoyant exact lower envelope for policy evaluation only.

Practical non-exact incumbents such as current TRA*, TFS, Theta*, HPA*, or a
bounded beam are competitors or seeds, never exactness oracles.

### Corpus partitioning

Use three partitions:

1. **Correctness:** exhaustive tiny domains, named degeneracies, independent
   witnesses, and seeded generated cases. Runtime is secondary.
2. **Selection:** scale and topology ladders with multiple queries per map,
   multiple maps per family, fixed manifests, and family-held-out splits.
3. **Stress:** memory ceilings, 1,000/10,000-step update traces, high primitive
   counts, duplicate portals, huge integer costs, near-collinear floats, and
   adversarial cache churn.

The same underlying geometry represented twice belongs to one split. Putting a
grid in training and its converted polygon scene in test is leakage.

### Common metrics

In addition to each public `visited_nodes` field, capture:

- build, conversion, incumbent, proof, validation, and total latency;
- cold and warm allocation counts/capacity growth;
- source and prepared bytes per primitive;
- frontier pushes/pops/stale pops/peak;
- domain states generated, dominated, discharged, and expanded;
- broad-phase candidates and narrow-phase predicate calls;
- path points and independently recomputed cost;
- certificate size, invalidations, and reuse;
- policy action, regret, fallback reason, and amortized break-even query.

Use at least three interleaved Criterion captures for final decisions. Treat a
confidence interval crossing a gate as inconclusive. Never compare absolute
timings from artifacts captured in different waves as if they were one run.

## Sequencing and stop rules

### Wave 0: freeze independent truths

1. Complete the independent exact oracles and discriminator corpora required by
   the surface documents.
2. Add cross-surface equivalence fixtures without conversion dispatch.
3. Freeze numeric, corner, obstacle-boundary, and portal-transition semantics.

Exit only when converted/original fixtures can state exactly which objective
and traversability contract is preserved.

### Wave 1: prove the two shared mechanisms

1. Add incumbent upper-bound entrypoints to one polygon and one navmesh or
   any-angle exact prover.
2. Build canonical primitives and a conservative polygon geometry index.
3. Make `VisibilityGraph` and `ContinuousShortestPathMap` consume the same
   prepared geometry in differential mode.
4. Add a second adapter only after the first clears false-negative gates.

Do not extract a public API in this wave.

### Wave 2: attempt the representation crossover

1. Implement grid boundary extraction as an any-angle oracle input.
2. Build one exact polygon-to-navmesh conversion family.
3. Build the navmesh constrained-polygon oracle only with real portal barriers.
4. Capture conversion break-even curves and retain losing converters as test
   generators when useful.

Stop a converter after any unexplained semantic mismatch. Performance tuning
before the certificate is trusted is wasted evidence.

### Wave 3: add reuse and batches

1. Add stable primitive IDs and revisions.
2. Implement feasibility-only dependency certificates, then proof dependencies.
3. Add polygon fixed-source batch queries, followed by the best second client.
4. Run long-lived traces to expose wraparound, stale heaps, and invalidation
   overreach.

### Wave 4: prototype window hierarchies

Develop weighted-grid and navmesh prototypes independently. Extract shared
topology only if both clear their private keep gates. Then try an any-angle or
polygon interval client. Do not let the hierarchy delay prime flat solvers.

### Wave 5: integrate measured infrastructure

1. Extract workspace components with two proven clients.
2. Train lifecycle policies only from fresh same-commit captures.
3. Validate by held-out family and publish explicit break-even tables.
4. Change public recommendations only in a separate promotion decision.

## Final recommendation

Start with the incumbent/proof supervisor and the prepared planar geometry
substrate. They have the broadest reuse, preserve each algorithm's independent
proof, and turn several proposals into cleaner experiments rather than a stack
of duplicate implementations.

In parallel, build the cross-surface equivalence pack and attempt the narrow
representation lifts. The highest-upside result may be that Condor does not
need a new universal algorithm at all: it needs trustworthy conversions and a
small portfolio of exact engines whose strengths are expressed in the right
representation. If that hypothesis fails, the same corpus will expose exactly
where the semantic or amortization boundary lies.

Treat dependency certificates and separator/window hierarchies as the next
ambitious wave. Leave generic workspaces and runtime dispatch until concrete
algorithms have earned them. Shared code should be the consequence of measured
commonality, never the premise of the research program.
