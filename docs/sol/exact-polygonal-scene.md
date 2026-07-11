# Exact polygonal scenes: visibility-graph research plan

## Decision summary

Condor's current `VisibilityGraph` is a deliberately simple exact baseline:
collect the request endpoints and every obstacle vertex, test every node pair
with the full scene predicate, materialize an undirected graph, then run
Dijkstra. On the current 17-scene stress pack it is the default for good
reason: it beats `TopologicalFractureSearch` (TFS) on 13 scenes and loses only
the four `pillar-forest` scenes. Its weakness is equally clear. The densest
forest takes about 3.70 ms versus 1.38 ms for TFS, because a query constructs a
dense graph using a visibility predicate which itself scans every obstacle
edge and sorts intersection parameters.

The best next implementation is not a new public algorithm name. It is an
exact, query-local visibility search core built from three independently
measurable changes:

1. retain only obstacle vertices at which a free-space shortest path can turn;
2. generate visibility edges lazily under Euclidean A*, beginning with the
   direct start-goal certificate;
3. accelerate every visibility test with a conservative edge spatial index.

Each layer must be benchmarked and revertible by itself. The first ambitious
alternative after that is a prepared tangent graph with per-query endpoint
overlays. The wild research branches are a continuous wavefront/event solver
and a certified topology/geometry hybrid; neither should displace the baseline
without a much larger scale corpus.

| Rank | Candidate | Exactness target | Expected payoff | Risk | Action |
| ---: | --- | --- | --- | --- | --- |
| 1 | Indexed lazy reflex-visibility A* | Same repo-exact contract as VG | Avoid most pair tests, reject irrelevant vertices, make each remaining test cheaper | Medium | Implement as three ablatable layers |
| 2 | Prepared static tangent graph + endpoint overlay | Same repo-exact contract | Amortize static geometry across one or many arbitrary endpoint pairs | Medium-high | Build after candidate 1 establishes reusable geometry internals |
| 3 | Exact incumbent hybrid: TFS upper bound + lazy VG proof | Same repo-exact contract | Use cheap direct/TFS paths to prune visibility search without trusting dispatch | Medium | Prototype after candidate 1 |
| 4 | Bidirectional implicit visibility search with certified stop | Same repo-exact contract | Reduce expansions on long slaloms and macro scenes | Medium-high | Standalone experiment, not mixed into rank 1 initially |
| 5 | Continuous wavefront event search | Exact in the current floating predicate model | Avoid all-pairs graph construction entirely | High | Research prototype only |
| 6 | Topology-first corridor certificates + exact local refinement | Exact with fallback; bounded mode only if explicitly selected | Collapse large scenes to a small corridor problem | Very high | Long-range experiment after a topology stress pack exists |

## Scope and correctness contract

This plan targets `SolverUseCase::ExactPolygonalScene` and the public
`PolygonPathfinder::search(&PolygonScene, PolygonSearchRequest)` contract. It is
based only on repository code, tests, fixtures, loop reports, and checked-in
benchmark artifacts.

Every exact candidate must preserve these behaviors:

- invalid non-walkable start and goal return the existing `InvalidStart` or
  `InvalidGoal` errors;
- invalid static scene geometry retains the current search behavior rather
  than panicking;
- `start == goal` returns the one-point, zero-cost path;
- reachable results contain a non-empty start-to-goal polyline whose every
  segment passes `PolygonScene::segment_is_walkable`;
- cost is Euclidean polyline length and matches the exact-cost oracle within
  the repository's `1e-9` tolerance;
- separators whose obstacle boundary lies on the world boundary stay sealed;
- no-path is returned only after a complete proof under the selected exact
  search, never from a heuristic timeout or portfolio guess;
- equal-cost path shape need not match the manifest witness unless a future
  fixture explicitly declares a canonical witness.

"Exact" here means exact relative to Condor's current `f64` geometry and
`EPSILON = 1e-9` predicates. The existing code is not mathematically exact
computational geometry: orientation, point-on-segment, equality, and distance
all use floating point and epsilon comparisons. None of the candidates below
may claim stronger robustness without a separate exact-predicate project.

An explicitly bounded approximate mode is acceptable only as a new opt-in API.
It must return its proven bound, for example `cost <= (1 + epsilon) * optimum`,
and must never be selected through the existing `VisibilityGraph` or
`SolverPortfolio::ExactPolygonalScene` entrypoint.

## Repository-grounded baseline

### Current algorithm and actual cost shape

`src/visibility_graph.rs` currently:

1. validates endpoint walkability and then the whole request;
2. constructs nodes `[start, goal, all unique obstacle vertices]` with a
   linear epsilon-dedup scan;
3. loops over every unordered node pair;
4. calls `scene.segment_is_walkable(start, end)` for each pair;
5. stores every visible edge twice in `Vec<Vec<(usize, f64)>>`;
6. runs Dijkstra from node 0 to node 1 with a duplicate-entry `BinaryHeap`.

If `V` is the number of retained vertices and `Eo` the number of obstacle
edges, there are `O(V^2)` candidate pairs. A current visibility check scans all
`Eo` edges, allocates an intersection-parameter vector, sorts and deduplicates
it, then samples each resulting interval. The practical construction shape is
therefore closer to `O(V^2 * Eo log Eo)` than to the textbook graph-search
cost. Dijkstra is usually secondary on the checked-in scenes.

The implementation also repeats static work on every query. The related
`ContinuousShortestPathMap` in `src/shortest_path_map.rs` independently
duplicates node collection, visibility graph construction, Dijkstra, heap
entry ordering, epsilon equality, and reconstruction. That is both a
performance opportunity and a drift risk.

### What the checked-in measurements say

The same-commit stress comparison captures 17 scenes with cost consistency on
17/17:

| Family | VG wins | TFS wins | Important shape |
| --- | ---: | ---: | --- |
| `macro-boulder-open` | 3 | 0 | VG about 3.4-9x faster |
| `u-trap-arena` | 3 | 0 | VG about 5.3-7.4x faster |
| `poly-slalom` | 1 | 0 | VG about 10x faster |
| `repeated-query-static` | 4 | 0 | one-shot VG about 5-7x faster than TFS |
| `stress-no-path` | 2 | 0 | VG about 1.8-2.4x faster |
| `pillar-forest` | 0 | 4 | TFS about 1.27-65.7x faster |

The forest scaling is the strongest signal. VG rises from about 151 us with 16
obstacle vertices to 980 us with 28, 492 us with 24, and 3,701 us with 48.
The non-monotonic individual values reflect geometry, but the dense-v3 result
shows the all-pairs construction cliff. TFS visits only 1-4 fracture nodes in
these scenes and wins all four.

Conversely, low TFS visited counts do not imply low latency. On
`u-trap-escape-south`, VG visits 10 graph nodes in about 21.5 us while TFS
visits 2 fracture nodes in about 158 us. `visited_nodes` is therefore not a
sufficient optimization metric for this lane.

The starter and stress packs are correctness and family discriminators, not a
scale study. The largest checked-in scene has 48 obstacle vertices. Choosing a
new asymptotic algorithm from only those sizes would be premature.

## Shared prerequisite: one instrumented geometry core

Before judging candidates, factor shared private machinery into a new
`src/polygonal_visibility.rs` module. Do not change the public API in this
stage. `src/visibility_graph.rs` and `src/shortest_path_map.rs` should consume
the same node, edge, and search helpers.

Add an opt-in inspection surface analogous to TFS:

```rust
pub struct VisibilityGraphDiagnostics {
    pub input_vertices: usize,
    pub retained_vertices: usize,
    pub candidate_pairs: usize,
    pub visibility_queries: usize,
    pub visibility_cache_hits: usize,
    pub obstacle_edges_considered: usize,
    pub visible_edges: usize,
    pub generated_neighbors: usize,
    pub heap_pushes: usize,
    pub stale_pops: usize,
    pub expanded_nodes: usize,
    pub peak_frontier_len: usize,
    pub peak_materialized_edges: usize,
}

pub struct VisibilityGraphInspection {
    pub result: PolygonSearchResult,
    pub diagnostics: VisibilityGraphDiagnostics,
}
```

`VisibilityGraph::inspect` should collect these counters; normal `search`
should compile or monomorphize tracking away, following
`TopologicalFractureSearch::inspect`. Add a phase-timing capture helper for
bench development (`validation`, `index_build`, `graph_build`, `search`,
`reconstruct`) but do not expose unstable timings in the library API.

This refactor is a keep only if cost/path validity is unchanged on every
fixture and its median latency regression is at most 3% on every current
family. It must land separately from algorithm changes so later ablations are
credible.

## Candidate 1: indexed lazy reflex-visibility A*

### Idea

Compose three exact transformations, measured separately.

**A. Turn-candidate filtering.** A shortest Euclidean path through polygonal
free space is straight except at obstacle vertices which can support a taut
turn. Determine each obstacle's winding from `Polygon::signed_area`, examine
the adjacent edge directions, and retain only vertices locally convex toward
the obstacle interior (equivalently reflex in free space). Preserve vertices
in epsilon-degenerate or sealed-boundary cases unless the filter can certify
they are unnecessary. Start and goal are always retained.

**B. Lazy implicit graph.** Check direct start-goal visibility first. If it is
walkable, return immediately; Euclidean distance is a global lower bound, so
that path is certified optimal. Otherwise run A* with
`h(v) = distance(v, goal)`. Do not prebuild adjacency. When a vertex is
expanded, enumerate potential neighbors, test visibility, and relax only
visible edges. Cache pair results for the rest of the query. A* remains exact
because the Euclidean heuristic is admissible and consistent for Euclidean
edge costs.

**C. Conservative edge index.** Build an immutable AABB hierarchy or uniform
bin index over obstacle edges. A segment query gathers only edge AABBs that
overlap the segment AABB, then runs the existing intersection and midpoint
logic on that conservative set. Never omit a possibly intersecting edge.
Sealed world-boundary edges must remain marked and tested. For tiny scenes,
skip the index under a measured fixed threshold.

### Correctness and optimality

- The direct path is optimal by the triangle inequality.
- Lazy generation changes when edges are discovered, not the graph being
  searched. With a complete neighbor enumeration it returns the same optimum
  as materialized VG.
- Euclidean A* is exact under nonnegative Euclidean edge weights.
- A conservative spatial index changes candidate rejection only; all possible
  intersections still reach the existing geometry predicate.
- Turn filtering is exact only after dedicated local-geometry tests establish
  winding independence, concave obstacle behavior, collinear vertices,
  boundary-sealed vertices, and epsilon-near-degenerate turns. Until then it
  must be behind a diagnostic flag and compare against all-vertex VG.

The safest implementation order is C, B, then A. C and B are mechanically
easier to prove; A has the highest geometry-proof burden.

### Exact implementation surface

- Add private `src/polygonal_visibility.rs` with `SceneEdgeIndex`,
  `VisibilityQuery`, node metadata, and cached pair keys.
- In `src/polygonal.rs`, add crate-private indexed equivalents of
  `segment_is_walkable`; keep the public method as the oracle/fallback.
- Refactor `src/visibility_graph.rs` into `search_impl<const TRACK: bool>` and
  add `VisibilityGraph::inspect` plus diagnostics.
- Reuse the static edge index and candidate filter from
  `src/shortest_path_map.rs`; do not alter its public builder contract yet.
- Re-export only diagnostics/inspection from `src/lib.rs` if the inspection
  pattern is intended to be stable. Keep index and policy types private.
- Extend `tests/visibility_graph_v0.rs` and
  `tests/polygon_scene_stress_pack_v0.rs`; add focused
  `tests/visibility_graph_geometry_reduction_v0.rs`.

### Risks and failure regimes

- A naive lazy graph still scans every retained vertex on each expansion and
  can perform nearly all `V^2` pair checks on no-path or weak-heuristic scenes.
- The visibility cache may add hashing overhead at current tiny sizes. Use a
  triangular dense bit/state array when `V` is modest; compare it against a
  hash map only at large `V`.
- Uniform spatial bins degrade when one long edge crosses many bins or all
  obstacles cluster in one bin. A BVH is less sensitive but costs more to
  build. Benchmark both, including the no-index threshold.
- Incorrect reflex classification can silently remove the only optimal turn.
  Epsilon-ambiguous vertices must default to retained.
- The current predicate gathers all intersection parameters and checks
  intervals. An index must preserve collinear-overlap endpoints, touching
  vertices, and sealed-boundary behavior; a simple proper-crossing test is not
  a valid replacement.

### Keep/revert gates

Keep each layer only when all correctness gates pass and fresh Criterion shows:

- no current family median regresses by more than 5%;
- geometric mean latency improves by at least 15% over all 17 stress scenes;
- `pillar-forest-dense-v3` improves by at least 35%;
- `macro-boulder-open` geometric mean does not regress by more than 3%;
- peak materialized edges or equivalent cache entries fall by at least 50% on
  256+ vertex generated forests for lazy mode;
- indexed visibility considers at least 60% fewer obstacle edges on 256+
  vertex dispersed scenes;
- exact cost differs from baseline by at most `1e-9` and result-found status is
  identical on every generated differential case.

If only the scale corpus wins and current scenes regress, retain a deterministic
threshold. That threshold must be selected on a training half of generated
seeds and confirmed on a frozen holdout half; do not tune per named fixture.

## Candidate 2: prepared static tangent graph with endpoint overlay

### Idea

Split static obstacle geometry from query endpoints. Precompute a graph of
only taut-supporting obstacle vertices and static visible tangent connections.
At query time, add start and goal as an overlay, connect each to visible static
nodes, add their direct edge when visible, and run exact A*. This is useful for
arbitrary repeated endpoint pairs, unlike `ContinuousShortestPathMap`, which
precomputes distances for one fixed source.

The first version can conservatively precompute the full filtered static
visibility graph. A stronger version generates only locally tangent visible
connections: for an edge `u-v` to participate in a taut shortest path, the
incident obstacle edges at each endpoint must not force the route through
obstacle interior. Keep the full graph as an oracle while proving this test.

### Correctness and optimality

The conservative prepared graph is exactly the same graph as one-shot VG after
separating endpoint edges, so overlay A* is exact. Tangent-only reduction is
exact only if every omitted visible edge is proven unable to occur on a taut
shortest path. Ambiguous local geometry retains the edge. A debug mode should
compare reduced and full prepared graphs on all fixtures and randomized valid
scenes.

### Exact implementation surface

- Add `PolygonVisibilityGraphBuilder` and `PreparedPolygonVisibilityGraph` in a
  new `src/prepared_polygonal.rs`, following the prepared-builder patterns
  already used by navmesh and grid lanes.
- Public traits should be distinct from fixed-source
  `PolygonShortestPathMapBuilder`: `preprocess(&PolygonScene)` then
  `search(PolygonSearchRequest)`.
- Store the scene edge index, retained static nodes, compact CSR adjacency,
  static memory byte estimate, and build diagnostics.
- Export the builder/prepared types from `src/lib.rs` only after benchmark and
  contract tests land.
- Add `SolverUseCase` guidance only after measured break-even is established;
  do not replace one-shot `VisibilityGraph` automatically.

### Risks and failure regimes

- Preprocessing is wasted for one query and static dense visibility can still
  require quadratic memory.
- Overlay connection can dominate when start/goal see many vertices.
- Scene cloning in the current fixed-source map is already a warning: prepared
  ownership and memory accounting need an explicit contract.
- Geometry mutation invalidates the structure; this is a static-scene type and
  must not imply incremental updates.

### Keep/revert gates

- Query-only median at 8 queries per scene must beat repeated one-shot VG by at
  least 2x including endpoint overlay work.
- End-to-end build plus queries must break even by at most 8 queries on 128+
  retained vertices and at most 32 queries on 32-127 vertices.
- Prepared memory must remain below `64 * V + 24 * visible_undirected_edges`
  bytes plus the documented scene/index storage, and below 256 MiB at the
  largest 2,048-vertex benchmark.
- No one-query portfolio promotion unless build+query is at least 10% faster
  than candidate 1.
- Revert tangent reduction if it saves less than 30% of static edges or causes
  more than a 5% query regression after build cost is excluded.

## Candidate 3: incumbent hybrid, TFS path plus lazy VG proof

### Idea

Use the direct path or a TFS result as an incumbent upper bound, then run lazy
visibility A* to prove optimality. Prune a state or edge relaxation when
`g + h >= incumbent_cost - EPSILON`. Return the incumbent only after the A*
lower-bound frontier certifies that no cheaper path exists. If TFS returns no
path, treat that only as absence of an incumbent; lazy VG remains the proof.

This is not heuristic dispatch. Both underlying solvers are currently exact,
but the hybrid's safety comes from the VG proof even if future TFS internals
change. It may help U-traps/slaloms where a good taut path is easy to find but
the visibility graph contains distracting alternatives. It will hurt scenes
where TFS's current latency dwarfs VG, so TFS must run under a small deterministic
work budget or be enabled only by a validated scene-shape policy.

### Correctness and implementation

The incumbent gives an upper bound; Euclidean A* gives lower bounds. Standard
branch-and-bound pruning is exact when only nodes whose lower bound cannot beat
the incumbent are removed. Add an internal limited TFS inspection mode that
may return `Option<PolygonPath>` plus work counters without claiming no-path.
Implement the hybrid initially as a private benchmark candidate in
`src/visibility_graph.rs`, with tests ensuring budget exhaustion falls back to
plain lazy VG.

### Risks and gates

- TFS setup is 5-10x VG latency on several current families; unrestricted TFS
  is unacceptable.
- Floating equality near the incumbent can over-prune. Use the same conservative
  epsilon policy as relaxation and confirm against baseline VG.
- Keep only if it improves at least two non-forest families by 15% or more,
  causes no family regression above 5%, and reduces lazy-VG expanded nodes by
  at least 25% where enabled. Otherwise keep candidate 1 alone.

## Candidate 4: bidirectional implicit visibility search

### Idea

Run consistent-heuristic searches from both endpoints over the implicit
visibility graph, sharing the visibility-pair cache. Maintain the best complete
path through a meeting vertex or cross-frontier edge. Stop only when the
minimum certified lower bound from both open sets cannot improve the incumbent.
Expand the side with the smaller lower bound or lower cumulative visibility
work, not merely the smaller heap.

### Correctness and implementation

This remains exact if both searches use valid potentials and the termination
condition is derived and tested against one-direction Dijkstra/A*. The main
implementation belongs in a separate private module
`src/bidirectional_visibility.rs`; premature reuse of ordinary bidirectional
grid stopping logic is risky because edges are generated lazily and meeting
can occur across an unexpanded edge.

Add differential tests over every fixture plus thousands of deterministic
small valid scenes. Instrument forward/reverse expansions, unique pair tests,
cross-frontier candidate tests, and termination lower bounds.

Keep only if unique visibility queries fall by at least 30% on long slalom and
macro scale families, runtime improves by at least 20% there, and no current
family regresses more than 5%. Revert if shared-cache coordination causes a
net loss on fewer than 128 vertices.

## Candidate 5: continuous wavefront event search

### Wild idea

Propagate a source-centered Euclidean wavefront through free space rather than
first constructing a visibility graph. A wavefront arc travels until an
obstacle vertex event creates new diffracted/rooted arcs; event keys are total
distance from the source. The first certified arrival at the goal is optimal.
Maintain dominance intervals on obstacle edges so a root is propagated only
where its distance function is minimal. In spirit, this constructs only the
part of the shortest-path map reached before the goal.

This is attractive because forests punish pairwise graph construction, while
the solution may interact with only a small subset of vertices. It also shares
conceptual output with the existing fixed-source shortest-path map lane.

### Correctness boundary

This candidate is exact only when event generation is complete, dominance
interval clipping is conservative, and the queue's first goal event is backed
by a global lower-bound certificate. A prototype may initially over-generate
events and compare every answer against VG. Any discretized angular bins or
sampled edge intervals are approximate and must expose a proven bound; without
such a proof they are diagnostic experiments, not solvers.

### Implementation and risks

- Add a separate `src/continuous_wavefront.rs`; do not entangle it with VG.
- Reuse `Point2`, scene validation, the edge index, and path result types.
- Represent a wavefront state as root vertex, root distance, target boundary
  interval, predecessor, and conservative lower bound.
- Add diagnostics for events created/popped/dominated, interval splits,
  active roots, and peak memory.
- Start with convex disjoint obstacles away from world boundaries, then add
  concave polygons, sealed boundaries, touching-at-epsilon cases, and no-path.

The main risks are event completeness, numerical ordering, interval explosion,
and difficult no-path proofs. Promote only after 100% differential agreement on
at least 100,000 deterministic small-scene queries and after it wins by 2x on
at least one 512+ vertex family without using more than 2x VG memory. Otherwise
retain it as research.

## Candidate 6: topology-first corridor certificates

### Wild idea

Build a coarse free-space connectivity skeleton from obstacle and world-boundary
relationships. A query first selects homotopy/corridor candidates on this small
topological graph. Each corridor is refined by exact taut geometry, producing
an upper bound. A global lower bound over all unexpanded corridors certifies
optimality. If the skeleton cannot establish completeness, fall back to lazy
VG. This makes the hybrid exact by construction while allowing huge portions
of a scene to disappear behind topology certificates.

A deliberately bounded variant could expand corridors until
`best_upper <= (1 + epsilon) * best_remaining_lower`; that variant needs a new
API carrying `epsilon`, achieved bound, and whether fallback was used.

### Implementation shape and risks

- New prepared module `src/polygonal_corridor.rs` with a static topology graph,
  conservative portal geometry, and query-local refinement queue.
- Exact mode must enumerate every potentially optimal corridor or invoke the
  VG fallback.
- Benchmark topology build separately from query, like candidate 2.
- The present corpus has almost no topological variety: rectangles, U-traps,
  slaloms, forests, and boundary walls. Add nested alternating corridors,
  many equivalent passages, dead-end combs, and narrow epsilon-clearance doors
  before evaluating this candidate.

Risks are combinatorial homotopy growth, hard lower bounds, and high prepared
memory. Keep only if 512+ vertex corridor/maze families see at least 3x query
speedup, fallback occurs on fewer than 5% of the frozen target corpus, and
build amortizes within 64 queries. Exact fallback frequency and time must be
reported, never hidden inside aggregate latency.

## Portfolio idea: certified racing, not guessed dispatch

The existing evidence already supports a family portfolio—VG for most current
families, TFS for forests—but named fixture families are not a production
selector. A cheap shape policy may use obstacle count, total vertex count,
vertices per obstacle, direct visibility, obstacle AABB density, and estimated
pair count. It must select only exact solvers, so misclassification affects
latency but not correctness.

Train thresholds on generated training seeds and freeze them before holdout.
Compare against the oracle selector (faster exact solver per query) and both
single-solver baselines. Promote only if the policy captures at least 70% of
the oracle selector's possible geometric-mean gain, adds under 2% overhead,
and has no family p95 regression above 15% versus the better robust default.
Do not put adaptive timing history into `VisibilityGraph`; reproducibility is
more valuable than a noisy self-tuner.

## Benchmark program

### Corpus

Keep the six-scene starter pack and 17-scene stress pack unchanged as regression
and continuity anchors. Add `fixtures/polygon_scene_scale_pack_v0.toml` with
deterministic generators or frozen generated scenes along these orthogonal axes:

| Axis | Required levels | Why |
| --- | --- | --- |
| Total obstacle vertices | 16, 32, 64, 128, 256, 512, 1,024, 2,048 | expose asymptotic crossover |
| Vertices per obstacle | 4, 8, 32, 128 | distinguish many-small from few-complex polygons |
| Visibility density | open/high, corridor/medium, screened/low | separate graph size from input size |
| Query outcome | direct, detour, long taut chain, no-path | expose early certificates and exhaustive search |
| Concavity | convex, shallow concave, deep U/comb | validate turn filtering and event completeness |
| Boundary relation | interior, one sealed edge, full separator | preserve Condor-specific boundary semantics |
| Clearance | ordinary, `1e-6`, `1e-9`-adjacent | expose epsilon instability without invalid geometry |
| Query reuse | 1, 2, 4, 8, 16, 32, 64, 256 | locate prepared break-even |

Use at least 10 frozen seeds per scale/family cell where generation is involved.
Split seeds 50/50 into tuning and holdout sets. Every generated fixture must
validate through `PolygonScene::validate`; exact costs should be cross-checked
by at least baseline VG and one independent solver where tractable. For scenes
too large for baseline VG, do not declare a cost oracle merely from the new
candidate: derive structural witnesses or retain them as performance-only until
an independent oracle exists.

Add adversarial microfixtures for:

- both polygon windings;
- collinear redundant obstacle vertices;
- concave vertices that must be filtered and convex vertices that must remain;
- a shortest path touching one vertex exactly;
- overlapping segment/obstacle-edge intervals;
- two epsilon-near-equal routes;
- duplicate request endpoint and obstacle vertex;
- sealed world-boundary travel attempts;
- direct start-goal paths through dense irrelevant forests;
- disconnected scenes where lazy search must exhaust its proof.

### Competitors and ablations

Run all of these from the same commit and Criterion process:

1. current materialized all-vertex VG;
2. refactored baseline with no optimization;
3. + edge index only (BVH and uniform-bin variants);
4. + direct certificate only;
5. + lazy Dijkstra (zero heuristic);
6. + lazy Euclidean A*;
7. + turn filtering;
8. full candidate 1;
9. current TFS;
10. incumbent hybrid with direct-only, budgeted-TFS, and unbudgeted-TFS
    ablations;
11. prepared full static visibility graph;
12. prepared tangent-reduced graph;
13. fixed-source `ContinuousShortestPathMap` only in the shared-source workload,
    not as an arbitrary-query competitor;
14. bidirectional candidate when ready;
15. wavefront/corridor prototypes only on their declared supported subsets.

### Metrics

Wall clock remains the decision metric, reported as Criterion slope and median
with confidence intervals. Also record:

- validation, index build, static preprocess, endpoint overlay, search, and
  reconstruction time;
- input/retained vertices, candidate pairs, unique visibility queries, cache
  hits, obstacle edges considered, visible edges, and materialized edges;
- expansions, relaxations, heap pushes, stale pops, peak frontier;
- returned point count and exact path cost;
- allocated bytes or, if not yet available, clearly labeled byte/node proxies;
- prepared structure bytes and build/query break-even count;
- hybrid fallback count, fallback time, and incumbent source;
- p50, p95, geometric mean, and per-family results—never only an overall mean.

`visited_nodes` must remain for API compatibility but must not stand in for
geometry work.

### Commands and artifact integration

Extend `benches/baseline.rs` with an opt-in `continuous-scale` pack and prepared
query groups. Extend `examples/capture_benchmark_report.rs::AlgorithmKind`
only for candidates intended to produce durable reports. During experiments,
use a separate example or bench-local enum so public report schemas do not
accumulate failed names.

Canonical recapture should follow the current pattern:

```sh
CONDOR_BENCH_PACKS=continuous-stress,continuous-scale cargo bench \
  --bench baseline -- --sample-size 30 --warm-up-time 1.0 --measurement-time 3.0
cargo run --example capture_benchmark_report -- continuous-stress visibility-graph
cargo run --example capture_benchmark_report -- continuous-stress topological-fracture-search
```

For final keep/revert, perform at least three interleaved runs per candidate and
baseline on an otherwise idle machine. Do not compare fresh numbers against
old checked-in absolute timings. Check in per-scenario reports and a comparison
document containing commit, command, timestamp, compiler profile, and whether
the numbers include preprocessing.

## Staged implementation plan

### Stage 0: measurement and differential foundation

1. Add VG diagnostics and phase capture without changing behavior.
2. Refactor duplicated visibility machinery shared by VG and fixed-source SPM.
3. Add scale generators/fixtures, holdout split, and adversarial geometry tests.
4. Capture fresh current VG/TFS baselines.

Exit only when the refactored baseline stays within 3% family median and all
current exact/no-path oracles pass.

### Stage 1: indexed visibility predicate

1. Implement conservative BVH edge index.
2. Differential-test indexed versus public full-scene predicate on fixture
   segments and deterministic random segments.
3. Add a tiny-scene bypass and compare BVH versus uniform bins.
4. Keep/revert by the candidate-1 gates before changing graph search.

### Stage 2: direct certificate and lazy A*

1. Add direct visibility fast path.
2. Add dense triangular visibility cache and lazy Dijkstra ablation.
3. Add Euclidean A* and exact termination.
4. Benchmark reachable, direct, no-path, and low-visibility families separately.

### Stage 3: turn-candidate reduction

1. Implement winding-aware classification in diagnostic-only mode.
2. Compare retained/full graph costs across adversarial tests and large
   deterministic differential corpus.
3. Default every ambiguous vertex to retained.
4. Enable only after zero mismatches and measured payoff.

### Stage 4: prepared arbitrary-query graph

1. Freeze private static graph representation from stages 1-3.
2. Add full static visibility preparation and endpoint overlay.
3. Add tangent edge reduction as a separate ablation.
4. Establish query-count break-even before adding public exports or portfolio
   guidance.

### Stage 5: exact hybrids

Prototype incumbent-TFS and bidirectional implicit search on candidate 1's
shared core. Keep each as a separate engine until its proof, counters, and
failure regimes are independently visible.

### Stage 6: wild branches

Implement wavefront events and topology-first corridors in isolated modules.
Require differential correctness before performance claims. A bounded variant
must introduce a bound-carrying result/API rather than weaken
`PolygonPathfinder`.

## Promotion rules

Do not change `SolverPortfolio::ExactPolygonalScene` merely because one scale
fixture wins. Promote a replacement for `VisibilityGraph` only when:

- all starter, stress, adversarial, and holdout differential tests agree;
- every existing family median is no worse than 5%;
- aggregate stress geometric mean improves at least 15%;
- 128-2,048 vertex scale slopes show a sustained advantage rather than one
  crossover point;
- p95 latency improves at least 20% on the target large-scene corpus;
- peak memory is no worse than baseline at 2,048 vertices;
- public error, path, cost, and determinism contracts remain documented;
- `cargo fmt --all` and
  `cargo clippy --all-targets --all-features -- -D warnings` pass.

If a candidate wins only forests, publish it as an exact specialist or a
deterministic portfolio branch. If it wins only repeated queries, publish a
prepared builder. If it wins only with an approximation bound, publish a new
bounded surface. The current simple VG should remain available as the oracle
and small-scene baseline even after a new default earns promotion.

## Prime recommendation

Start with the reusable geometry core and candidate 1, in the order edge index,
lazy Euclidean A*, then conservative turn filtering. That sequence attacks the
measured forest cliff while retaining small-scene VG's strengths, and each
step has a clear exactness argument and ablation. Build candidate 2 from the
same core once one-shot search is stable. Use TFS as both a competitor and a
budgeted incumbent source, not as an assumed replacement. Reserve wavefront
events and topology-first corridors for the new 256-2,048 vertex corpus where
their complexity has a fair chance to matter.
