# Repeated polygonal fixed source: exact algorithm research plan

## Scope and non-negotiable contract

This proposal targets Condor's `SolverUseCase::RepeatedPolygonalFixedSource`
surface, currently represented by `ContinuousShortestPathMap`,
`PolygonShortestPathMapBuilder`, and `PreparedContinuousShortestPathMap`. It is
derived only from repository code, tests, fixtures, loop records, and checked-in
benchmark artifacts. None of the ideas below depends on web research.

The product contract to preserve is:

- one immutable, validated `PolygonScene` and one fixed source per prepared map;
- many point-goal queries in the same continuous two-dimensional free space;
- exact Euclidean shortest-path cost and a valid free-space witness polyline;
- explicit no-path for separated free-space components;
- source validation at build time and the current goal-result behavior at query
  time;
- obstacle-boundary travel and vertex contact remain legal wherever
  `PolygonScene::segment_is_walkable` accepts them;
- deterministic results under the existing `1e-9` comparison policy;
- no raster approximation, clearance inflation, or silent switch to a navmesh
  cost model;
- preprocessing, retained memory, and query work are reported separately.

Equal-cost path shape is not an optimization contract. A candidate may select a
different exact witness, but it must recompute to the reported cost and pass the
same segment-validity checks. Any bounded or approximate idea must be exposed as
such and must not replace the exact public surface.

## What the repository implementation actually does

`src/shortest_path_map.rs` currently implements a source-rooted visibility
graph:

1. `validate_source` revalidates world bounds, every polygon, pairwise obstacle
   disjointness, and the source.
2. `collect_nodes` stores the source and every distinct obstacle vertex.
3. `build_visibility_edges` tests every node pair with
   `PolygonScene::segment_is_walkable` and materializes an undirected weighted
   adjacency list.
4. one Dijkstra run stores the exact distance and one predecessor for each
   node;
5. every goal query calls `validate_goal`, then linearly scans every node. For
   each finite-distance node it calls `segment_is_walkable(node, goal)` and
   minimizes `distance[source,node] + |node-goal|`.

This is exact on Condor's current point-agent polygon contract: a Euclidean
shortest path is direct or bends at obstacle vertices, and the final bend must
see the goal. But the implementation is a useful correctness baseline, not yet
a geometric shortest-path map in the point-location sense.

Let `V` be the stored source-plus-obstacle-vertex count and `E` the total number
of obstacle edges. The present shape is approximately:

- preprocessing: `V choose 2` walkability tests, each scanning `E` edges,
  allocating intersection parameters, sorting them, and repeatedly checking all
  obstacles at samples; plus `O((V + M) log V)` Dijkstra over `M` visible pairs;
- retained state: cloned scene, `O(V)` labels/predecessors, and `O(M)` adjacency
  while building (the final prepared map currently discards adjacency);
- query: static-scene validation again, then `V` full walkability tests, so the
  nominal scan is `O(V E log E)` before accounting for repeated point-in-polygon
  checks;
- reconstruction: `O(k)` for `k` path vertices.

The most important repository-specific observations are:

- `PolygonScene::validate_goal` calls `validate_static` on every query even
  though the prepared map owns an immutable clone already validated at build
  time.
- `segment_is_walkable` allocates `Vec<f64>`, visits every obstacle edge,
  sorts/deduplicates parameters, and calls `point_is_traversable`, which scans
  obstacles again. Query cost is therefore much larger than the public
  `visited_nodes` counter suggests.
- `visited_nodes` in the prepared query is always the number of stored nodes
  examined, including unreachable nodes; it is not comparable to Dijkstra
  settled nodes in `VisibilityGraph`.
- the source itself is already candidate node zero, so a direct source-goal
  visibility test can establish a strong incumbent before any other terminal
  test.
- full graph adjacency is needed only during preprocessing. The prepared map
  keeps labels and predecessors, so graph-construction memory can be made
  temporary or streamed.
- the starter artifact has only 0--2 obstacles and the stress repeated-query
  capture has one four-vertex obstacle and four goals. It proves reuse and cost
  parity, not scale.
- checked-in capture timings are single `Instant` samples. The roadmap and
  benchmark tracker explicitly still classify this lane as capture-only; there
  is no Criterion-backed prepared-map benchmark in `benches/baseline.rs`.

The checked-in values illustrate why a stronger harness is mandatory. On the
four-goal stress group, preprocessing is recorded as about 45 us and every
query as about 23--24 us while scanning only five nodes. On starter slalom,
nine-node queries are about 49--53 us. These are mechanism clues, not stable
performance comparisons.

## Ranked candidates

| Rank | Candidate | Kind | Exactness | Primary bet |
| ---: | --- | --- | --- | --- |
| 1 | Prepared geometry kernel plus direct-incumbent query | Incremental foundation | exact | remove repeated validation, allocation, and irrelevant-edge work |
| 2 | Lower-bound terminal hierarchy | New exact query index | exact | prove most vertices cannot beat the incumbent without testing visibility |
| 3 | Taut/reflex vertex reduction and streamed visibility graph | Exact graph reduction | exact after proof gates | avoid vertices and edges that cannot be shortest-path bends |
| 4 | Batched goal engine | Exact data-parallel API | exact | amortize candidate traversal and geometry work across queued goals |
| 5 | Visibility-region inverted index | Wildly new prepared map | exact | replace per-query segment tests with point location in precomputed regions |
| 6 | Source-rooted portal-window propagation | Wildly new continuous-Dijkstra map | exact | query inside one cell from a compact propagated wavefront |
| 7 | Certified adaptive cell atlas | Hybrid, explicitly bounded fallback | exact with fallback; bounded mode optional | learn locally constant winning terminals while retaining a proof path |
| 8 | Lazy promotion portfolio | Exact policy/hybrid | exact | avoid paying full preprocessing when the actual query count is small |

Candidates 1 and 2 are the prime first implementation wave. Candidate 3 is the
best preprocessing experiment. Candidate 4 is valuable only for consumers that
can expose batches. Candidates 5 and 6 are the serious attempts at a true
sublinear-query shortest-path map, not cosmetic variations on the current
visibility scan. Candidate 7 is deliberately unconventional and should remain
behind a certification/fallback boundary. Candidate 8 makes every result easier
to use honestly because it accounts for unknown query lifetime.

## Candidate 1: prepared geometry kernel plus direct-incumbent query

### Idea

Compile the immutable scene once into a query-oriented geometry kernel:

- validated obstacle and edge arrays;
- obstacle and edge axis-aligned bounding boxes;
- a deterministic BVH over edges and a second coarse obstacle BVH for point
  containment;
- reusable scratch buffers for intersection parameters;
- a fast goal-only endpoint check that does not repeat static validation.

At query time, first test `source -> goal`. If it is walkable, Euclidean
distance is a global lower bound and therefore the exact answer; return
immediately. Otherwise scan candidate terminals as today, but use the prepared
kernel. A segment needs exact intersection work only against edges whose boxes
overlap its box. Point containment needs only obstacles whose boxes contain the
point. Preserve the current exact predicates and parameter/midpoint checks for
all broad-phase survivors.

This candidate attacks work visible in the current five- and nine-node
artifacts. It does not require a new shortest-path proof, and every later
candidate benefits from the same kernel.

### Correctness and optimality

- BVH tests are rejection-only. Any edge or obstacle that could intersect or
  contain a tested point must survive its inclusive, epsilon-expanded box.
- Narrow-phase behavior remains `segment_intersection_parameters`, sorted
  parameter samples, midpoint samples, and `point_is_traversable` semantics.
- Direct visibility is exact because no obstacle-free path can be shorter than
  the Euclidean source-goal distance.
- If direct visibility fails, minimizing the unchanged source-label plus final
  segment formula returns the same optimum as the baseline.
- Static validation occurs once because neither the cloned scene nor compiled
  geometry can mutate through the prepared-map API.
- Do not replace the current epsilon policy with an approximate predicate in
  this wave.

### Repository implementation shape

1. Add crate-private `PreparedPolygonScene` in `src/polygonal.rs` or a focused
   `src/polygon_geometry.rs`. It owns the validated `PolygonScene`, flat
   `PreparedEdge { start, end, bounds, obstacle_index, edge_index }` records,
   deterministic BVH nodes, and endpoint/segment methods.
2. Split `PolygonScene::segment_is_walkable` into a shared narrow-phase engine
   parameterized by a candidate-edge iterator. Keep the public method behavior
   identical and use an all-edges iterator there.
3. Change `PreparedContinuousShortestPathMap.scene` to the prepared kernel.
   `ContinuousShortestPathMap::preprocess` validates/builds it once and uses it
   for graph construction and queries.
4. Add a crate-private `PolygonQueryWorkspace` or a `RefCell`-free caller-owned
   workspace API for scratch reuse. The ordinary `query` stays `&self` and can
   use a small stack buffer plus local spill vector; a later
   `query_with_workspace` can expose allocation-free repeated operation without
   forcing synchronization into the map.
5. Add `PreparedGeometryDiagnostics` and a non-hot `inspect_query` path:
   static validations, direct hits, BVH nodes visited, broad-phase edge
   candidates, narrow-phase edge tests, parameter count, point-in-polygon
   candidates, terminal candidates, and scratch reallocations.
6. Focus tests in `src/polygonal.rs` and
   `tests/continuous_shortest_path_map_v0.rs`; add differential random-valid
   scenes only if generated deterministically from an in-repo seed.

### Risks and failure regimes

- Tiny scenes can lose to BVH traversal and larger prepared state. Use a
  measured linear/BVH cutoff, initially explicit rather than self-tuning.
- Collinear boundary overlap and endpoint touches are where overly aggressive
  bounding-box rejection becomes incorrect. Expand boxes by the same epsilon
  and add focused tests for boundary travel, grazing, shared coordinates, and
  zero-length source-goal segments.
- Interior point tests cannot be inferred only from edge intersections; retain
  exact endpoint and midpoint traversability checks.
- Interior mutability for shared scratch would make `query(&self)` contention
  and `Sync` semantics surprising. Prefer caller-owned workspaces.

### Instrumentation, ablations, and gates

Ablate independently: validate-once only; scratch reuse only; obstacle boxes;
edge BVH; direct-first; and the combined kernel. Test linear cutoffs at `E = 8,
16, 32, 64`.

Keep the combined foundation if it has zero result/cost/path-validity
mismatches, improves query geometric mean by at least 25% for `V >= 32`, keeps
tiny `V <= 9` queries within 5%, and improves preprocessing by at least 15% for
`V >= 64`. Retained memory must stay below 96 bytes per obstacle edge beyond
the owned scene. Revert individual layers that contribute less than 5% while
adding more than 16 bytes per edge or any public API complexity.

## Candidate 2: lower-bound terminal hierarchy

### Idea

The current query performs an expensive visibility test for every labeled
vertex even when most cannot improve the answer. Build a binary hierarchy over
terminal vertices. Each node stores:

- the axis-aligned box of its points;
- `min_source_distance`, the minimum precomputed source label in the subtree;
- a leaf range in a deterministic point array.

For goal `g`, every terminal in a subtree has candidate cost at least

`min_source_distance + distance(g, subtree_box)`.

Push the root into a min-heap keyed by that lower bound. Establish an incumbent
with direct source-goal visibility when possible, then expand the lowest-bound
tree node. At a leaf, order terminals by their individual lower bound
`distance[source,v] + |v-g|`, test exact visibility, and update the incumbent.
Stop when the minimum remaining hierarchy bound is not less than the incumbent
under the baseline epsilon rule. This is branch-and-bound over an exact finite
candidate set, not a heuristic nearest-neighbor query.

An optional stronger node bound stores several distance bands or a small set of
representative `(point, source_distance)` lower envelopes. It must remain a
lower bound; the simple box/min-label form is the proof baseline.

### Correctness and optimality

- Bounding-box distance is no greater than the distance to any contained
  vertex.
- `min_source_distance` is no greater than every contained label, so their sum
  is a valid lower bound even though the two minima may come from different
  vertices.
- A subtree is pruned only when its lower bound cannot beat a witnessed,
  walkable incumbent.
- Unreachable vertices are omitted or retain infinity and cannot create an
  answer.
- Exact visibility and path reconstruction remain unchanged at winning leaves.
- The source must be represented, tested separately, or included in the tree so
  open-space queries remain correct.

### Repository implementation shape

1. Add `TerminalHierarchy` and packed `TerminalNode` arrays in
   `src/shortest_path_map.rs` initially; split to
   `src/shortest_path_map/terminal_hierarchy.rs` if the module grows.
2. Build by median split on the longest box axis with stable index tie breaks.
   Store terminal indices rather than duplicate points/distances.
3. Add a small query heap whose entries are hierarchy node index and `f64`
   lower bound. Leaves use fixed-size insertion sort for 4--16 terminals.
4. Keep `PreparedContinuousShortestPathMap::query` as the public path and add
   `inspect_query` diagnostics: hierarchy nodes popped/pruned, leaves reached,
   terminals lower-bounded, visibility tests, incumbent updates, winning
   terminal, and stop slack.
5. Add an exhaustive test-only baseline query that scans all terminals. Compare
   found/no-path, exact cost, and winner validity on every starter/stress goal
   plus generated goal grids.

### Risks and failure regimes

- `min_source_distance` can be too loose when one cheap vertex expands a large
  spatial subtree. Distance-band nodes or best-first leaf layout are later
  ablations, not reasons to weaken pruning safety.
- No-path goals have no incumbent and can force the full tree plus heap
  overhead. Candidate 1's connected-component classification or Candidate 6's
  cell map can repair that regime.
- Dense equidistant rings may also visit most leaves.
- Tree construction and retained memory do not pay off at tiny `V`.

### Instrumentation, ablations, and gates

Ablate leaf sizes `4, 8, 16, 32`; split by longest axis versus variance; direct
incumbent on/off; box/min-label versus 2/4 distance-band summaries; linear scan
below `V = 16, 32, 64`.

Keep if visibility tests fall by at least 70% and query median falls by at least
35% on `V >= 64`, no large reachable family regresses more than 10%, and memory
is at most 48 additional bytes per terminal. A no-path regression is acceptable
only for an explicitly dispatched specialist and must remain below 15%; otherwise
add component rejection or retain linear scan for that regime.

## Candidate 3: taut/reflex vertex reduction and streamed visibility graph

### Idea

The baseline includes every obstacle vertex. For a shortest path among polygon
obstacles, only vertices at which a locally taut free-space turn is possible
need become graph nodes. Classify each obstacle vertex from polygon orientation
and adjacent edges, then retain only obstacle-convex/free-space-reflex corners.
Collinear vertices can be removed when doing so preserves the same boundary
segment. Keep exceptional vertices required by world-boundary separators or
degenerate epsilon policy until tests prove they are removable.

Then avoid retaining the full adjacency graph during Dijkstra. Generate visible
neighbors for one settled node into scratch, relax them, and discard the edge
list. A second variant builds visibility rows once into compressed upper-triangle
storage to distinguish memory pressure from repeated geometric work. The query
terminal set uses the same reduced corners.

The more ambitious preprocessing variant replaces pairwise tests with a
deterministic angular sweep around each retained vertex using the prepared edge
kernel. Events enter/leave an active occluder set; only the nearest blocker in a
ray direction can hide a vertex. Because equal-angle, collinear, and boundary
events are delicate, pairwise BVH construction remains the oracle until the
sweep passes exact differential tests.

### Correctness and optimality

- A removed vertex must have a local shortcut across its adjacent boundary
  contacts or be collinear and redundant; otherwise it remains.
- The proof is obstacle-orientation aware. Never assume fixture winding. Compute
  signed area after validation and normalize classification logically without
  rewriting user geometry.
- Source and goal remain explicit terminals even when coincident within epsilon
  with retained vertices.
- Streaming changes only storage. Dijkstra relaxations and final labels are
  identical if generated visibility rows are identical.
- Angular-sweep output must be checked as an undirected visibility relation and
  differentially equal to pairwise narrow-phase output before promotion.

### Repository implementation shape

- Add `Polygon::signed_area`, adjacent-edge accessors, and crate-private
  `shortest_path_support_vertices` in `src/polygonal.rs`.
- Refactor node collection and graph construction in both
  `src/shortest_path_map.rs` and `src/visibility_graph.rs` to consume one shared
  support-vertex function. Keep an all-vertex baseline behind tests/inspection.
- Add `VisibilityRowProvider` internally with `PairwiseMaterialized`,
  `PairwiseStreamed`, and later `AngularSweep` implementations.
- Add fixtures with clockwise/counter-clockwise polygons, convex obstacles,
  concave obstacles, redundant collinear vertices, boundary-attached
  separators, and corridors whose optimum touches a corner.

### Risks, measurements, and gates

Concave polygons, boundary-attached obstacles, and collinear grazing are the
failure surface. A superficially plausible classifier can silently remove a
required bend. This candidate gets a stricter gate than a hot-path rewrite:
exhaustive all-goal-grid differential parity against the all-vertex baseline on
small scenes plus every repository oracle.

Report input vertices, retained vertices, candidate pairs, visible pairs,
narrow-phase tests, streamed row regenerations, peak scratch, heap work, and
preprocess memory. Keep vertex reduction if it removes at least 30% of vertices
on the new concave/collinear families or at least 20% corpus-wide and improves
large-scene preprocessing by 25% with zero mismatch. Keep streaming if it cuts
peak graph memory by 60% without slowing preprocessing more than 15%. Keep an
angular sweep only if it adds at least 25% over BVH-pairwise at `V >= 256`; its
complexity is not justified on smaller wins.

## Candidate 4: exact batched goal engine

### Idea

Add an opt-in `query_many(&[Point2], &mut Workspace)` path. Process goals in
blocks and traverse terminals once per block. Reuse endpoint validation,
hierarchy traversal buffers, obstacle candidates, and path reconstruction
scratch. For uniform or clustered goal batches, organize goals in a goal BVH:
terminal/subtree lower bounds can reject entire goal groups, and an edge BVH
node can be tested against multiple segment boxes before narrow phase.

The simple first implementation is structure-of-arrays and exact scalar
narrow phase. Portable SIMD is an ablation only for distance/AABB arithmetic;
geometric predicates stay scalar unless lane-by-lane parity is proven.

### Correctness and implementation

Each output must be byte-for-byte equivalent in result status and within the
same exact-cost epsilon to an independent `query`. Batching changes order and
reuse, not candidate sets or pruning proofs. Preserve input order and duplicate
goals. One invalid/no-path goal must not affect neighbors in the block.

Add a default trait method to `PolygonShortestPathMap` only after the concrete
API proves useful; initially implement an inherent
`PreparedContinuousShortestPathMap::query_many`. Extend
`examples/capture_continuous_shortest_path_map_report.rs` and Criterion with
batch sizes `1, 4, 16, 64, 256, 1024`, uniform and clustered goals, duplicate
fractions, and mixed reachable/no-path batches.

Keep if per-goal median improves at least 25% at batch 16 and 45% at batch 256,
while batch 1 stays within 5% of ordinary query and temporary memory remains
below `O(batch + V)` plus 64 bytes per active goal. Do not promote if consumers
must artificially delay latency-sensitive queries to manufacture batches.

## Candidate 5: visibility-region inverted index

### Idea

For every reachable support vertex `v`, precompute the exact free-space region
visible from `v`. A goal's winning candidate is still
`distance[source,v] + |v-goal|`, but candidate eligibility becomes point
containment in `v`'s visibility region rather than a fresh segment test.

A naive query would still test every region. Build an inverted planar index:

1. compute visibility polygon boundaries from obstacle vertices and world
   bounds using the same exact narrow-phase oracle;
2. overlay their edges into deterministic planar cells, or triangulate free
   space and clip each visibility region to cells;
3. each atomic cell stores the set of vertices visible everywhere in its
   interior, plus boundary-event rules;
4. locate the goal's cell in `O(log C)` and minimize the weighted Euclidean
   functions for that cell's candidate set.

A less memory-heavy first version indexes visibility-region AABBs in an R-tree,
then exact-tests polygon containment for survivors. It removes segment-edge
intersections while avoiding the full arrangement.

### Correctness and optimality

- Visibility polygon construction must include legal obstacle-boundary contact
  exactly as `segment_is_walkable` does.
- A region/cell may exclude a vertex only with a certified non-visibility
  result. Boundary goals use explicit edge/vertex event handling or fall back to
  the exact baseline.
- The final minimization uses the original source labels and Euclidean distance,
  so candidate selection remains exact.
- A debug verifier should retest the chosen segment and optionally all omitted
  candidates on sampled queries.

### Implementation and risks

Prototype in `src/shortest_path_map/visibility_regions.rs` using Candidate 1's
prepared edges. Add `VisibilityRegion`, `RegionIndex`, point-location result,
boundary/fallback reason, and retained-byte accounting. Extend polygon tests
with goals exactly on region rays, obstacle vertices, and epsilon offsets to
both sides.

Arrangement complexity and memory can be quadratic or worse in adversarial
scenes. Region boundaries are numerically fragile, and the current `f64`
predicate policy is not a symbolic arrangement kernel. Start with the R-tree of
independent regions and an exact fallback on boundary ambiguity; attempt the
overlay only if region candidate density remains high.

Keep the indexed-region version if it eliminates at least 90% of per-query
segment narrow-phase calls, improves `V >= 128` query median by 60%, and retains
less than 8 times the current prepared-map bytes. Revert the full arrangement if
build time exceeds current preprocessing by 5 times or if break-even exceeds
1,024 queries on the declared repeated-query corpus.

## Candidate 6: source-rooted portal-window propagation

### Idea

Build a deterministic constrained decomposition of free space into convex
cells, then propagate exact source wavefront windows across cell portals. A
window is an interval on a portal plus an unfolded image/root and additive
distance that describes exact shortest paths reaching every point in that
interval. Split windows at dominance intersections; discard a window only when
another is no worse over its whole interval. Continue until no cell receives an
improving window.

At query time:

1. locate the convex cell containing the goal;
2. evaluate that cell's surviving windows plus direct source visibility;
3. choose the minimum exact distance;
4. follow window parents across portals, fold image segments back, and tauten
   only with certified walkability.

This is a true source-rooted shortest-path map: expensive wavefront propagation
is paid once and a goal touches only one cell's local envelope.

### Correctness boundary

The candidate is exact only if:

- the decomposition covers precisely the current polygon free space, including
  boundary-attached obstacles and holes, with non-overlapping convex cells;
- every portal crossing is represented;
- window propagation includes all source-to-cell homotopy classes;
- dominance tests are valid over entire portal intervals;
- query evaluation includes every nondominated local window;
- reconstructed paths pass the raw `PolygonScene` validator and recompute to
  the selected cost.

Never cap window count in the exact type. A capped variant is explicitly
bounded/approximate and must report its bound or fall back to the visibility
graph when certification is unavailable.

### Repository implementation shape

- Reuse or extract deterministic triangulation/decomposition support only where
  it preserves the raw polygon contract; do not silently route through the
  existing manually supplied navmesh fixtures.
- Add `src/continuous_decomposition.rs` for cells, portals, point location, and
  raw-scene validation.
- Add `src/shortest_path_map/portal_windows.rs` for window propagation,
  dominance, parent chains, and query evaluation.
- Keep `ContinuousShortestPathMap` stable. Introduce an experimental
  `PortalWindowShortestPathMapBuilder` implementing the same
  `PolygonShortestPathMapBuilder` trait, so benchmarks compare honest prepared
  solvers.
- Add inspection output: cell/portal counts, windows created/split/dominated,
  maximum windows per portal/cell, propagation queue pops, query windows
  evaluated, point-location steps, and reconstruction portals.

### Risks and gates

This has the highest implementation and numeric risk. Symmetric corridors can
create many equal windows; sliver cells magnify floating-point ambiguity;
boundary separators and concave obstacles stress decomposition. Use the current
visibility graph as an always-available differential oracle and reject/fallback
on ambiguous dominance rather than deleting a possibly optimal window.

Stage it through: decomposition validation; one-cell direct query; corridor
propagation without dominance; dominance with exhaustive sampling plus analytic
endpoint/intersection checks; parent reconstruction; full corpus; scale corpus.

Keep as a specialist if query median improves by at least 80% for `V >= 128`,
preprocessing stays below 4 times current SPM, retained memory below 6 times,
and amortized break-even is at most 128 queries. It may remain valuable with a
slower build than Candidate 5 if its query and memory scale are substantially
better.

## Candidate 7: certified adaptive cell atlas

### Idea

Build a quadtree over world bounds. At each free-space cell, try to certify that
one terminal `v` wins and sees every point in the cell. Certification combines:

- the cell lies inside `v`'s visibility region;
- an upper bound on `distance[source,v] + |v-g|` over the cell;
- lower bounds for every competing terminal hierarchy subtree;
- no bound overlap within the baseline epsilon.

Certified cells answer with one terminal and no search. Ambiguous cells split.
Cells that reach depth/size limits store no answer and fall back to Candidate 2
or 5. Thus the default form is exact regardless of certification coverage.

An explicitly bounded mode may stop earlier and store a candidate set whose
upper-minus-lower gap is at most `delta`; that mode must return the certified
additive bound and use a distinct public name. It must never masquerade as
`ContinuousShortestPathMap`.

### Implementation and evaluation

Add `CertifiedGoalAtlas` under `src/shortest_path_map/goal_atlas.rs`, built from
the terminal hierarchy and visibility-region primitive. Store Morton-ordered
leaves, certification terminal/candidate range, bound gap, and fallback marker.
Point location is bitwise tree descent after a world-bounds check.

Measure certified area fraction, certified query fraction, depth histogram,
fallback rate, build time, bytes/leaf, and exact-verifier failures. Ablate max
depth `6, 8, 10, 12`, minimum cell size, certification with corners only versus
analytic cell bounds (corners alone are not a proof), and query distributions.

Keep the exact-fallback atlas if it certifies at least 80% of uniform-area goals
and 60% of adversarial-near-boundary goals, improves overall query median by
50%, and breaks even by 256 queries. Revert if the atlas exceeds 128 bytes per
certified leaf or if certification time dominates current preprocessing by more
than 5 times. The bounded mode needs separate product approval and zero cases
where observed error exceeds its declared bound.

## Candidate 8: lazy promotion portfolio

### Idea

The public use case says repeated, but the map does not know whether it will
receive two goals or two million. Add an exact lifecycle policy:

- start with prepared geometry and one-shot `VisibilityGraph` or a lazy
  source-label engine;
- retain geometry/visibility rows discovered by early queries;
- after measured cumulative work crosses a fixed threshold, finish the
  source-rooted labels and terminal index;
- optionally promote again to visibility regions or portal windows only when
  observed query count/distribution predicts break-even under conservative
  measured costs.

The simplest safe version does not reuse partial shortest-path state: it counts
queries and synchronously builds Candidate 1+2 at a fixed threshold. A more
ambitious version caches pairwise visibility rows and source labels, but it must
produce the same exact answer before, during, and after promotion.

### Correctness and implementation

Each phase calls an exact solver. Promotion occurs between queries under an
exclusive mutable handle or an atomically replaced immutable map; no query sees
half-built state. Add `AdaptiveContinuousShortestPathMap` as an experimental
type rather than hiding latency spikes in the stable builder. Expose
`warm_up_to(level)` for latency-sensitive consumers.

Instrumentation belongs in `src/shortest_path_map.rs` and the benchmark report:
queries per phase, cumulative online work, cached rows/bytes, promotion reason,
promotion latency, pre/post query percentiles, and predicted versus realized
break-even.

Keep only if it stays within 10% of the best exact competitor at every tested
query count `Q` and improves geometric mean total cost across unknown-lifetime
workloads by 20%. Revert adaptive prediction if a simple fixed threshold is
within 5%; deterministic policy is preferable to a fragile model.

## Benchmark authority required before selection

### Criterion lanes

Extend `benches/baseline.rs` with a dedicated `continuous-prepared` pack filter
and three separate benchmark IDs per builder/scene/group:

- `BUILD/<builder>/<scene>/<scale>`: construct and `black_box` the map;
- `QUERY/<map>/<scene>/<goal-role>`: build outside the timed loop, query one
  goal repeatedly with result/cost consumed;
- `BATCH/<map>/<scene>/<distribution>/<Q>`: build outside, execute a frozen goal
  list, consume every result;
- `TOTAL/<builder>/<scene>/<distribution>/<Q>`: build and execute the exact
  frozen sequence inside one iteration for amortization truth.

Add `benchmark_polygon_shortest_path_map` analogous to
`benchmark_prepared_navmesh_pathfinder`. Do not derive build or query claims from
`capture_continuous_shortest_path_map_report.rs`; extend that example only for
deterministic counters and artifact serialization. Criterion captures need
sample size, warmup, measurement time, compiler profile, and commit identity.

### Corpus matrix

Retain all starter and stress scenes, but add a prepared-map scale pack with
frozen in-repo generation and exact VisibilityGraph witnesses:

- obstacle/vertex scales near `V = 4, 16, 64, 128, 256, 512, 1024`;
- convex macro boulders, concave U/comb/spiral shapes, pillar forests, ordered
  slaloms, narrow corridors, boundary separators, disconnected pockets, and
  redundant-collinear polygons;
- clockwise and counter-clockwise winding;
- open-space controls and direct-visibility-heavy scenes;
- goals uniformly distributed in free space, clustered in one region, along
  obstacle boundaries, epsilon-offset from visibility events, adversarially
  chosen to maximize candidate tests, and no-path goals;
- query counts `Q = 1, 2, 4, 8, 16, 32, 64, 128, 256, 1024, 4096` per fixed
  scene/source;
- source positions central, near boundary, inside a concavity, and in a small
  disconnected component.

Use fixed goal manifests, not runtime random sampling, so every competitor sees
the same order. Maintain a small exhaustive grid of goal points for differential
correctness and a larger timing-only set whose sampled results are still
validated against the baseline before timing.

### Competitors

Every wave includes:

- current `ContinuousShortestPathMap` at the parent commit;
- the same implementation with only instrumentation disabled/enabled to price
  counters;
- `VisibilityGraph` rebuilt per query;
- `TopologicalFractureSearch` per query;
- Candidate 1 linear query and Candidate 1+2 hierarchy query;
- all retained experimental prepared builders;
- a no-preprocess direct-visibility fast path as an open-space control.

`Polyanya` or prepared navmesh algorithms are informative only on scenes
converted through a separately timed, contract-checked decomposition. They must
not be presented as raw-`PolygonScene` competitors without conversion cost and
path validation.

### Metrics

Record distributions, not one-shot points:

- build median/slope and 95% confidence interval;
- query median, p95, p99, and worst frozen-goal latency;
- total `BUILD + Q * QUERY` and directly timed `TOTAL`;
- peak resident or allocator-tracked build memory, retained map bytes, query
  scratch high-water bytes, and allocations/query;
- input/retained vertices, candidate/visible edges, Dijkstra pushes/pops/stale
  pops;
- terminal lower-bound checks, exact visibility tests, edge broad/narrow-phase
  tests, point-containment tests, direct-hit rate, fallback rate;
- result parity, absolute/relative cost error, path-cost recomputation error,
  invalid segment count, and no-path disagreement;
- derived ns per terminal considered, ns per narrow-phase edge, and queries per
  second for batch lanes.

`visited_nodes` alone is insufficient. Preserve it for API compatibility, but
add algorithm-specific diagnostics so a reduced terminal test count is visible.

## Amortization and break-even rules

For candidate `c` and baseline `b`, measure build costs `P_c`, `P_b` and steady
query costs `q_c`, `q_b` on the same scene/distribution. When `q_c < q_b`, report

`Q_break_even = ceil(max(0, P_c - P_b) / (q_b - q_c))`.

If `q_c >= q_b` and `P_c > P_b`, there is no break-even; report infinity rather
than hiding it in a geometric mean. For batches use measured `B_c(Q)` rather
than assuming linear query cost. Also report break-even against one-shot
`VisibilityGraph` and TFS:

`P_c + sum(query_c[i]) <= sum(one_shot[i])`.

Use lower confidence bound for the saved query time and upper confidence bound
for extra preprocessing when making a keep claim. This produces a conservative
break-even. Report per-family values and p50/p90 across scenes; never average
away a family with infinite break-even.

Portfolio policy bands should begin as evidence labels, not magic constants:

- `Q <= 4`: one-shot/lazy control;
- `Q = 8..64`: Candidate 1 or 1+2;
- `Q >= 128`: region/window/atlas candidates may amortize;
- batch-capable consumers: Candidate 4 is evaluated independently of lifetime.

Change these bands only from same-commit measurements.

## Cross-candidate keep/revert gates

Every exact candidate has hard gates:

- zero found/no-path/validation disagreement on repository fixtures;
- zero cost mismatch above `1e-9` absolute or the baseline's effective
  comparison policy;
- every returned segment passes the raw scene validator;
- recomputed polyline cost agrees with reported cost;
- deterministic replay under fixed inputs;
- no panic on valid scenes/goals and explicit handling of ambiguous numeric
  cases;
- `cargo fmt --all`, all focused/full tests, and
  `cargo clippy --all-targets --all-features -- -D warnings` clean.

Performance promotion to the default additionally requires:

- at least 25% geometric-mean query improvement over current SPM on the declared
  repeated corpus;
- at least 15% improvement in total cost at the candidate's declared minimum
  query count;
- no family p95 regression above 10% unless dispatch keeps that family on the
  baseline;
- finite p90 break-even no greater than 128 queries for a general prepared-map
  replacement, or an explicit specialist role;
- retained memory no more than 2 times baseline for incremental candidates, 8
  times for region/atlas research, and 6 times for portal windows;
- results reproduced in at least three fresh Criterion runs with overlapping
  direction of effect.

Instrumentation overhead must be below 3% in an inspection-disabled build or
the counters move behind a separate path. A candidate that wins only one named
fixture, only one goal order, or only with stale checked-in timings is reverted.

## Staged implementation program

### Stage 0: authority and diagnostics

1. Add the Criterion prepared build/query/batch/total lanes.
2. Freeze scale scenes and goal distributions in a new fixture pack.
3. Add exact differential and path-validation matrices.
4. Capture the current SPM, VisibilityGraph, and TFS on the same commit.
5. Add non-hot inspection counters and retained/scratch byte estimates.

No algorithm is selected before this stage. It closes the current capture-only
evidence gap.

### Stage 1: low-risk exact foundation

Implement Candidate 1 as independently ablatable commits: validate once,
direct-first, scratch reuse, obstacle boxes, edge BVH. Keep the public builder
and trait names stable. Rebaseline after each mechanism and retain only measured
contributors.

### Stage 2: exact terminal pruning

Implement Candidate 2 over the prepared geometry kernel. Retain linear scan as
an explicit control and tiny/no-path fallback. Run leaf-size and summary
ablations, then choose deterministic cutoffs from scale curves.

### Stage 3: preprocessing reduction and batching

Develop Candidate 3 behind the all-vertex oracle and Candidate 4 behind an
inherent API. These can proceed independently after the shared kernel stabilizes.
Do not combine graph reduction and angular sweep in one experiment; their
correctness and performance contributions must remain separable.

### Stage 4: true shortest-path-map branches

Prototype Candidates 5 and 6 as separate builders implementing the existing map
traits. Visibility regions reuse current graph labels; portal windows replace
the graph formulation. Each gets its own exact differential harness, retained
memory report, and break-even curve. Do not merge them into a single ambitious
branch before either has standalone evidence.

### Stage 5: certified atlas and lifecycle policy

Build Candidate 7 only after region membership and terminal bounds are trusted.
Build Candidate 8 from measured build/query curves, first with fixed promotion
thresholds. Promote a portfolio default only after it is within 10% of the best
exact solver across all tested lifetimes.

## Recommended first wave

The best immediate sequence is:

1. benchmark authority plus query diagnostics;
2. validate-once and direct-source incumbent;
3. prepared edge/obstacle BVH with scratch reuse;
4. lower-bound terminal hierarchy;
5. taut/reflex reduction as a separately proved preprocessing experiment.

That sequence can materially improve the current implementation without
changing its exactness proof, and it creates the geometry/indexing primitives
needed by the wilder region, portal-window, and certified-atlas algorithms. The
most important strategic point is not to overfit the present four-goal,
one-obstacle stress artifact: first build the scale-and-lifetime authority, then
let preprocessing cost, query distribution, memory, and conservative break-even
decide which prepared map deserves promotion.
