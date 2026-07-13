# Exact navmesh routing: from prepared corridor heuristics to certified search

## Decision summary

`TRAStarBuilder` is Condor's curated exact-navmesh entrypoint, but its current
implementation does not establish global Euclidean optimality. It prepares
adjacency and portal lookup, runs deterministic breadth-first search on cells,
materializes the first minimum-hop corridor, seeds that corridor with portal
midpoints, and applies a visibility-based string pull plus coordinate descent
over portal endpoints. The refinement can improve that one corridor; it cannot
prove that another equal-hop or longer-hop corridor has a shorter geometric
path. The checked-in benchmark does not expose this gap because it contains one
three-cell corridor with no topological choice.

The next work should therefore improve the solver's proof surface before adding
another waypoint-cache policy. The prime candidates are:

| Rank | Candidate | Contract | Best workload | Recommendation |
| ---: | --- | --- | --- | --- |
| 0 | Exactness discriminator pack plus independent corner-visibility oracle | Exact in Condor's current `f64` navmesh domain | Tests and small/medium queries | Build first; it is the acceptance oracle for every other candidate |
| 1 | Prepared portal-corner visibility graph with lazy endpoint overlay A* | Exact after the stated turn-set proof and differential validation | Static navmesh, repeated arbitrary queries | Primary production candidate |
| 2 | Rooted portal-interval A* | Exact after successor/dominance proof | Large one-shot or repeated queries where visibility graphs become dense | Primary ambitious candidate; develop against candidate 0 |
| 3 | Certified TRA* incumbent plus exact proof search | Exact because TRA* supplies only an upper bound | Easy corridors and repeated game-like traffic | Add after candidate 1 or 2; never trust dispatch alone |
| 4 | Separator hierarchy with exact boundary-distance overlays | Exact | Very large static meshes with many long-distance queries | Prepared scale candidate |
| 5 | Bidirectional portal-interval cones | Intended exact; high proof burden | Long corridors with large search depth | Research prototype |
| 6 | Bounded portal-beam/spanner mode | Explicit `(1 + epsilon)` or empirical-only bound, depending construction | Hard real-time budgets | Separate opt-in API only |

In parallel, a low-risk engineering pass should add a direct-visibility
certificate, remove per-expansion neighbor sorting, reuse scratch storage, and
replace tree-based portal lookup with compact indexed arrays. Those changes make
the current solver faster but do not make it exact.

Do not continue the current midpoint-cache lineage without new evidence. A
portal midpoint costs two additions and two divisions. The adaptive descendants
wrap that value in `BTreeMap`, `VecDeque`, linear recency removal, and often a
`Mutex`; the cost-aware policy scans a whole tier to evict one entry. The
checked-in artifacts already show the portal-transition cache at roughly 85.4
us median on the sole scenario versus 28.5 us for unprepared `TAStar`, while the
policy-profile descendant is about 28.8 us and Polyanya about 22.5 us. These
runs are not same-capture proof and there is no checked-in base-TRA report, but
they provide no reason to optimize cache policy before measuring the actual
hot phases.

This proposal is derived only from repository source, tests, fixtures, loop
records, and checked-in benchmark artifacts. No web research is used.

## Scope and exactness contract

The target is `SolverUseCase::ExactNavmeshRouting`, the public
`PreparedNavmeshBuilder`/`PreparedNavmesh` shape, and the current
`NavmeshSearchResult` semantics.

An exact candidate must preserve:

- invalid non-walkable endpoints return `InvalidStart` or `InvalidGoal`;
- endpoints lying in multiple cells retain the connected-pair behavior of
  `Navmesh::query`, rather than arbitrarily rejecting a valid route;
- disconnected components return no path;
- `start == goal` returns one point, zero cost, and deterministic statistics;
- found paths start and end at the exact query points;
- every returned segment and every turn passes the current portal-aware
  `Navmesh::path_is_walkable` contract;
- cost is the sum of Euclidean `f64` segment lengths;
- the returned cost is globally minimal in the walkable domain represented by
  the enabled convex cells and portal subsegments, within a reviewed numeric
  tolerance;
- duplicate cell-pair portals and points on shared boundaries do not silently
  collapse to the first portal unless that choice is proven harmless;
- deterministic input produces deterministic path cost and tie-breaking.

"Exact" here is relative to Condor's existing floating geometry. Validation,
point containment, portal welding, segment intersections, and equality use
`f64` with `1e-9`-style tolerances. Polyanya adaptation additionally quantizes
points to `f32` and welds keys rounded at `1e-9`. No candidate should claim
mathematically exact computational geometry without a separate robust-predicate
project.

Use a scale-aware comparison for new proof engines:

```text
cost_equal(a, b) := abs(a - b) <= 1e-10 * max(1, abs(a), abs(b))
```

Keep the legacy `1e-9` fixture acceptance while migrating, and record both
absolute and relative error. Search ordering must not use the tolerance as a
non-transitive heap comparator. Heap keys use `total_cmp`; tolerance applies
only to stale-label, dominance, and final certificate checks.

Any bounded candidate must be additive. It must expose its requested bound and
the achieved certificate in the result or diagnostics. It must not replace
`TRAStarBuilder`, `Polyanya`, or the exact portfolio route silently.

## Repository-grounded baseline

### What `TRAStarBuilder` actually prepares

`TRAStarBuilder::preprocess` delegates entirely to
`StaticPreparedNavmeshBuilder`. That builder:

- clones the complete navmesh;
- creates `Vec<Vec<usize>>` adjacency in original portal order;
- creates per-cell portal vectors;
- creates a directed `BTreeMap<(usize, usize), NavmeshPortal>`;
- keeps only the first portal for a duplicate directed cell pair.

There is no geometric search preprocessing, connected-component label, point
location index, search workspace, lower-bound table, or exact-path structure.
`Navmesh::query` still scans every cell for each endpoint and performs a fresh
connectivity BFS before `search_prepared_cell_corridor` performs another BFS.

### Query pipeline and cost shape

`search_with_midpoint_seed` currently performs:

1. `prepared.query(query)`, which linearly locates cells and may BFS the cell
   graph;
2. a second deterministic BFS to the selected goal cell;
3. a `to_vec` and `sort_unstable` of every expanded cell's neighbors;
4. corridor reconstruction through one portal per cell pair;
5. midpoint construction or lookup for each corridor portal;
6. `pull_string`, whose inner shortcut test calls the global
   `Navmesh::segment_is_walkable` predicate;
7. up to `portal_count` coordinate-descent passes, testing two portal endpoints
   at every position with two global segment predicates each;
8. another string pull, two path-cost scans, and one or more complete
   `path_is_walkable` validations.

For `C` cells, `P` corridor portals, and `G` total cell edges, cell search is
`O(C + E)` plus repeated sorting. The local refinement has up to `O(P^2)` point
visits. Each walkability call scans every cell edge, gathers intersection
parameters, sorts them, and repeatedly scans cells for point location. Geometry
work, not midpoint arithmetic, is the credible hot path.

### Why the current result is not globally certified

Cell-hop count is not a lower bound that orders corridors by geometric path
length. A corridor with two wide, badly placed portals can be longer than a
three-hop corridor whose portals align with the query. BFS also commits to the
first sorted equal-hop parent. Local endpoint refinement never changes the cell
sequence. It follows that the algorithm can return a walkable local optimum
without examining the globally shortest corridor.

Even within a chosen corridor, `pull_string` is not the classic ordered-portal
funnel algorithm. It greedily deletes a previous seed when the global navmesh
predicate accepts a shortcut. The later coordinate descent considers only the
current point and the two portal endpoints. It is useful optimization, but the
code contains no proof that this finite set and update order find the continuous
minimum through the corridor.

The test in `tests/tra_star_v0.rs` encodes the honest current posture: TRA* must
not be worse than `ChannelSearch` and must not beat Polyanya's reference cost.
It does not require equality with Polyanya. The exact benchmark labels therefore
describe the intended lane and Euclidean cost model more strongly than the
implementation proves.

### Waypoint descendants do not change the path

Every current TRA* descendant calls the same `search_with_midpoint_seed` and
ultimately supplies the same portal midpoints. Static, lazy, adaptive LRU,
two-tier, cost-aware, admission, promotion, demotion, and policy-profile variants
change only how those midpoints are retained. They cannot improve path quality,
cell expansions, funnel work, or walkability cost.

Several data-structure choices are hostile to such a cheap cached value:

- `WaypointLruCache::promote` linearly scans a `VecDeque`;
- segmented caches repeat linear removal;
- `WaypointCostAwareCache::select_eviction_candidate` scans a whole tier;
- every adaptive lookup holds one mutex while computing a miss;
- keys and entries live in pointer-heavy `BTreeMap`s;
- the capacity is fixed at 256 regardless of mesh or workload;
- admission uses portal width (`segment_cost(portal.start, portal.end)`) as the
  "cost signal", not measured recomputation cost or reuse benefit.

These policies may be useful templates for expensive cached transition data in
a future engine. They are not yet justified for midpoints.

### Current evidence is too narrow

`fixtures/navmesh_benchmark_pack_v0.toml` has one scenario: three rectangular
cells, two length-3 portals, one fixed start/goal pair. There is only one cell
corridor. The checked-in reports therefore cannot measure:

- topological optimality;
- equal-hop corridor choice;
- longer-hop-but-shorter geometry;
- scaling in cells, portals, portal width, or polygon vertices;
- one-shot versus warm repeated-query break-even;
- cache hit/miss behavior or capacity pressure;
- concurrency and mutex contention;
- duplicate portals between one cell pair;
- endpoint overlap across shared boundaries;
- no-path search effort;
- point-location cost on large meshes;
- `f64` versus Polyanya `f32` divergence.

`fixtures/navmesh_pack_v0.toml` adds a straight two-cell fixture, the same bend,
and two disconnected rectangles. `fixtures/practical_navmesh_pack_v0.toml` adds
a straight case and a fixed U-turn. These are valuable contract fixtures, not a
selection corpus.

## Candidate 0: discriminator corpus and portal-corner visibility oracle

Status: landed for correctness-foundation work.

Checked-in surfaces:

- corpus: `fixtures/navmesh_exact_discriminator_pack_v1.toml`
- loader: `load_navmesh_exact_discriminator_pack()` in `src/navmesh/mod.rs`
- independent oracle: `tests/support/navmesh_exact_oracle.rs`
- differential tests: `tests/navmesh_exact_discriminator_v1.rs` (serial via
  `.config/nextest.toml` `oracle-exact` group)
- opt-in scale/traffic generators: `CONDOR_NAVMESH_ORACLE_SCALE=1` with
  `just test-navmesh-oracle <test>`
- frozen corpus evidence includes ring-hole routing, alternating portal slalom,
  and varied traffic-trace queries.
- two bounded independent authorities agree on the frozen corpus when the mesh
  has at most `MAX_CORRIDOR_ORACLE_CELLS = 8` cells: the portal-corner
  visibility graph and an exhaustive deduplicated simple-corridor canonical
  ordered-portal funnel in `tests/support/navmesh_exact_oracle.rs`.
- opt-in generated ladder scale checks above 8 cells exercise only the corner
  oracle; funnel differential evidence is limited to the 8-cell authority cap.

Deferred from this packet:

- `examples/capture_benchmark_report.rs` discriminator capture
- Criterion scale/trace benchmark groups

Honest TRA* posture:

- `TRAStarBuilder` is not globally exact in the `f64` navmesh domain.
- Three frozen evidence fixtures record `documented_tra_star_cost` versus oracle
  optimum without treating TRA* suboptimality as a failing CI assertion.
- Current frozen evidence fixtures:
  - `equal-hop-wide-portal-trap` (oracle `7.0`, documented TRA* `14.704699910719626`)
  - `longer-hop-aligned-portals` (oracle `9.0`, documented TRA* `16.48196849029075`)
  - `equal-hop-narrow-bottom-trap` (oracle `8.0`, documented TRA* `15.704699910719626`)

### Algorithm

Build a deliberately simple exact reference graph for each query:

1. collect start, goal, every cell vertex, and every portal endpoint;
2. epsilon-deduplicate while preserving all incident cell/portal metadata;
3. connect every node pair for which an independent portal-aware segment
   validator accepts the segment;
4. run Dijkstra with Euclidean edge weights;
5. validate the reconstructed polyline with the public navmesh predicate;
6. report both the reference result and detailed graph/geometry counters.

The inclusion of all cell vertices and portal endpoints is intentionally
conservative. Artificial convex-decomposition vertices add graph nodes but do
not remove any route. Portal endpoints are necessary because a shortest path
can be forced to turn where an enabled portal subsegment ends even when the
underlying two cell polygons share a longer boundary.

The proof obligation is: every shortest path in Condor's domain can be
straightened between consecutive query endpoints, union-boundary vertices, or
portal endpoints. All such turn locations are in the graph, and all legal
straight pieces are graph edges. Write this proof beside the implementation.
If epsilon-degenerate overlaps make classification ambiguous, retain the node
and edge; the oracle favors completeness over speed.

Do not make the oracle circular. Add a slow validator in test support that
walks a segment through sorted cell-boundary events and checks the exact portal
crossed at each cell-set transition. It can share low-level orientation helpers,
but not `Navmesh::segment_is_walkable` control flow. Differentially compare the
two predicates and treat disagreements as domain bugs before judging solvers.

### Corpus

Add a new `fixtures/navmesh_exact_discriminator_pack_v1.toml` and loader with:

- direct same-cell and cross-cell visibility;
- two equal-hop corridors where sorted-cell BFS picks the longer one;
- a longer-hop corridor that is geometrically shorter;
- wide-versus-narrow portal choices;
- alternating high/low portal slalom;
- portal endpoint forced turns;
- multiple portals for the same cell pair;
- start/goal on a portal endpoint, portal interior, cell edge, and multi-cell
  shared vertex;
- holes, U-turns, rings, dead ends, and disconnected components;
- clockwise and counter-clockwise cell vertex order;
- large and tiny coordinates, near-collinear edges, and portal endpoints near
  cell vertices;
- equal-cost symmetric alternatives;
- traffic traces with hot corridors, scans, phase changes, and uniform random
  endpoint pairs.

For tiny planar complexes with at most eight cells, enumerate every reachable
start-cell × goal-cell pair, deduplicate simple corridors, and solve each with
a canonical ordered-portal funnel. The minimum across corridors is a second
independent oracle. Compare it to the corner graph and fail corpus generation
if they disagree.

### Implementation surface

- Landed: `tests/support/navmesh_exact_oracle.rs`,
  `fixtures/navmesh_exact_discriminator_pack_v1.toml`,
  `load_navmesh_exact_discriminator_pack()` in `src/navmesh/mod.rs`, and
  `tests/navmesh_exact_discriminator_v1.rs`.
- Deferred: benchmark capture and Criterion scale/trace groups remain future
  evidence work. Opt-in generated ladder checks compare both authorities only at
  eight cells; larger ladders remain corner-oracle reachability smoke only.
  Opt-in traffic traces use eight-cell meshes and stay within the funnel cap.

### Keep gates

Candidate 0 is infrastructure, so latency is not a keep criterion. Keep when:

- both independent oracles agree on found/no-path and cost for every frozen
  fixture;
- all exact candidates match oracle cost under the tolerance policy;
- at least three cases fail the current first-corridor TRA* cost check, proving
  the corpus discriminates the known gap;
- mutation tests that choose the second equal-hop corridor, skip a portal, or
  accept a non-portal boundary crossing are caught;
- generated cases reproduce from a recorded seed and minimize on failure.

## Candidate 1: prepared portal-corner visibility graph

### Idea

Move the conservative reference graph into a build-once/query-many production
shape. Preprocess only static turn candidates and their mutual legal visibility.
At query time, add start and goal as an overlay, connect them lazily to static
nodes, and run exact Euclidean A*.

The first production version should retain all unique cell vertices and portal
endpoints. A later ablation may remove decomposition-only collinear vertices or
edges which cannot support a taut turn, but ambiguous geometry always stays.

Preprocessing:

1. validate the navmesh and label connected components;
2. create stable `TurnNodeId`s with incident cells and portal endpoints;
3. build a conservative cell-edge/portal spatial index;
4. test static node visibility within compatible components;
5. store undirected adjacency in compact CSR with `f64` lengths;
6. optionally build landmark lower-bound tables after the base engine wins.

Query:

1. indexed point-location returns all containing cells for each endpoint;
2. reject invalid/disconnected endpoints under current semantics;
3. test direct visibility first and return it as a global certificate;
4. lazily connect start and goal to compatible static nodes;
5. run A* over the static CSR plus two overlay nodes with straight-line `h`;
6. terminate when the minimum live lower bound cannot beat the goal label;
7. reconstruct and run the public path validator as a safety assertion.

### Correctness and optimality

The direct segment is globally optimal by the triangle inequality. Otherwise,
the turn-set proof from candidate 0 establishes that the graph contains a path
with globally optimal cost. Every graph edge is independently legal. Euclidean
edge costs are nonnegative, and straight-line distance is an admissible,
consistent heuristic. A* over the complete graph therefore returns the global
optimum.

Static preprocessing must not bake one connectivity choice for boundary
points. Overlay nodes carry all containing cells and may connect through any
compatible component exactly as `Navmesh::query` permits.

### Exact implementation files and APIs

- Add `src/algorithms/prepared_navmesh_visibility.rs`.
- Add `PreparedNavmeshVisibilityGraphBuilder` and
  `PreparedNavmeshVisibilityGraph` implementing existing prepared traits.
- Factor a crate-private `NavmeshGeometryIndex` into
  `src/navmesh/prepared.rs` or a new `src/navmesh/geometry_index.rs`.
- Use `Vec<usize>` offsets, compact node IDs, and parallel `Vec<NodeId>` /
  `Vec<f64>` edge arrays; do not use `BTreeMap` in the query hot loop.
- Add an internal reusable `NavmeshSearchWorkspace` with generation-stamped
  label/parent/closed arrays and a heap. Expose `search(&self, query)` first;
  consider `search_with_workspace` only if consumers need allocation control.
- Add diagnostics and inspection before public promotion:

```rust
pub struct ExactNavmeshDiagnostics {
    pub endpoint_cells_considered: usize,
    pub direct_visibility_tests: usize,
    pub overlay_candidates: usize,
    pub overlay_visibility_tests: usize,
    pub static_nodes: usize,
    pub static_directed_edges: usize,
    pub expanded_states: usize,
    pub relaxed_edges: usize,
    pub heap_pushes: usize,
    pub stale_pops: usize,
    pub peak_frontier: usize,
    pub geometry_edges_considered: usize,
}
```

- Add focused tests in `tests/prepared_navmesh_visibility_v1.rs` and reuse the
  candidate-0 differential suite.
- Wire the builder into `benches/baseline.rs` and capture tooling under a new
  algorithm slug; do not rename `TRAStarBuilder` until it wins and migration is
  deliberate.

### Risks and failure regimes

- Static visibility can be quadratic in turn nodes and memory.
- Endpoint overlay can test most nodes in open maps.
- The current segment predicate is expensive enough to dominate preprocessing
  unless the geometry index safely reduces candidates.
- Collinear portal fragments and duplicate portals complicate node metadata.
- Large open, finely tessellated meshes contain many artificial vertices even
  though a direct query exits immediately.
- Dynamic cell/portal availability invalidates the prepared graph; preserve the
  existing rebuild contract.

### Benchmark and ablations

Compare against `TRAStarBuilder`, `Polyanya`, `TAStar`, `ChannelSearch`, and the
candidate-0 oracle. Capture preprocess separately, cold query, warm query,
1/2/4/8-thread shared-prepared throughput, and end-to-end totals for query counts
`Q = 1, 2, 4, 8, 16, 64, 256, 1,024`.

Ablate:

- Dijkstra versus Euclidean A*;
- full endpoint overlay versus lazy overlay;
- no geometry index versus uniform bins versus AABB hierarchy;
- all cell vertices versus certified turn filtering;
- fresh vectors versus generation-stamped workspace;
- binary heap versus a measured indexed/d-ary heap;
- CSR versus `Vec<Vec<Edge>>`;
- direct-visibility certificate on/off.

### Numeric keep/revert thresholds

Keep only if:

- found/no-path and cost match candidate 0 on 100% of frozen and generated
  cases; zero illegal paths are tolerated;
- warm median query is at least 1.5x faster than current TRA* at 256+ cells and
  at least 2x faster by `Q = 16` on 1,024+ cells;
- no frozen family regresses more than 10% in query-only median; use a
  deterministic small-mesh fallback if it does;
- preprocessing plus queries breaks even versus repeated current TRA* by
  `Q <= 16` at 256 cells and `Q <= 32` at 1,024 cells;
- peak prepared bytes stay below `96 * N + 24 * E_undirected` plus one navmesh
  clone and the documented geometry index;
- a 4,096-cell corpus stays below 256 MiB;
- 4-thread throughput reaches at least 3x one-thread throughput, proving no
  shared mutable cache bottleneck.

Revert turn filtering independently if it removes less than 20% of nodes or
causes any oracle mismatch. Revert a spatial index if it reduces geometry-edge
tests by less than 50% at 1,024 cells or adds more than 5% query latency.

### Break-even formula

For build time `B`, candidate query time `q_c`, and baseline query time `q_b`,
the measured break-even query count is:

```text
Q_break_even = ceil(B / max(q_b - q_c, positive_minimum))
```

Report the value per scenario and size bucket. Do not average build time from
one mesh family with query savings from another.

### Staged implementation

1. Land candidate 0 and the discriminator pack.
2. Land the conservative all-node prepared graph with Dijkstra.
3. Add overlay A* and direct certificate.
4. Add geometry index and compact CSR as separate ablations.
5. Add workspace reuse and concurrency benchmarks.
6. Prove and ablate turn filtering.
7. Promote only after frozen holdout thresholds pass.

## Candidate 2: rooted portal-interval A*

### Idea

Search continuous reachable intervals on directed portals instead of enumerating
visible corner pairs. A state contains:

- a root point (start or a forced-turn portal endpoint);
- a directed portal and a visible subinterval on it;
- exact cost from start to the root;
- the predecessor needed to reconstruct the taut path.

From a state, project the visibility cone through the current convex cell onto
each outgoing portal. Split the projection at occluding endpoints. If the root
sees the successor interval, propagate it without changing root. When tautness
forces a turn, create endpoint-rooted successor states and add the root-to-endpoint
distance. The A* key is root cost plus the minimum Euclidean distance from the
root through the interval to the goal. Goal visibility produces an incumbent;
search continues until the frontier lower bound certifies it.

This is a new engine derived from the repo's convex-cell and portal structure,
not another midpoint policy. It avoids a dense visibility graph and explores
only intervals relevant to the query.

### Correctness and optimality

The implementation needs a source-level proof note covering:

1. every valid taut path induces a sequence of generated interval states;
2. projection through a convex cell neither loses reachable points nor admits
   points outside enabled portal transitions;
3. every forced turn occurs at a represented portal endpoint or start;
4. dominance removes a state only when another state covers its complete
   interval with no greater root-to-interval lower envelope;
5. the heuristic is a lower bound;
6. termination compares the best certified goal with the minimum live lower
   bound.

Do not use a single scalar `g` for a whole interval if cost varies across it.
Store the root representation which defines the distance function, or split the
interval until one root function applies. Numeric ambiguity retains both states.

### Implementation surface

- Add `src/algorithms/portal_interval_astar.rs` with private interval geometry.
- Reuse `StaticPreparedNavmesh`, but add stable directed portal IDs and
  orientation-aware outgoing portal slices in `src/navmesh/prepared.rs`.
- Add `PortalIntervalAStarBuilder` / `PreparedPortalIntervalAStar` only after an
  internal prototype passes candidate 0.
- Store states in arena vectors with compact predecessor IDs; use a heap of
  `(lower_bound, deterministic_tie, state_id)`.
- Add `PortalIntervalDiagnostics`: generated, split, dominated, re-opened,
  expanded, endpoint-rooted, goal-visible, max intervals per directed portal,
  peak arena bytes, and numeric-ambiguity fallbacks.
- Add `tests/portal_interval_astar_v1.rs` and property tests for interval
  projection, clipping, dominance, and reconstruction.

### Risks and failure regimes

- Interval dominance is the highest correctness risk.
- Nearly collinear portal chains can create many tiny overlapping intervals.
- High-degree cells can fan out many successors.
- Duplicate portals and endpoint-on-multiple-cell queries require explicit
  directed identities, not `(from_cell, to_cell)` lookup.
- Arena growth can exceed a visibility graph on adversarial slaloms.
- Reconstructing a numerically legal path may require retaining exact chosen
  crossing points, not rerunning a different funnel.

### Benchmark, gates, and break-even

Use the same corpus and competitors as candidate 1. Add portal-count, cell
degree, corridor-depth, and interval-fragmentation ladders. Ablate dominance,
direct-goal tests, eager versus lazy endpoint rooting, state pooling, and
straight-line versus landmark lower bounds.

Keep when:

- it has zero differential mismatches against candidate 0;
- query-only geometric-mean latency beats candidate 1 by at least 20% at 1,024+
  cells or uses at least 50% less prepared memory;
- median generated states stay below `8 * directed_portals` and p99 below
  `32 * directed_portals` on the frozen corpus;
- no interval family is more than 15% slower than the faster of candidate 1 and
  current TRA*;
- preprocessing breaks even by `Q <= 8` at 1,024 cells, since this structure
  should require much less static pair work than candidate 1;
- numeric-ambiguity fallback occurs on less than 0.1% of normal-scale queries;
  every fallback must remain exact, not drop the state.

Revert any dominance optimization on the first correctness mismatch. Keep a
slower coverage-safe mode as the oracle for optimized interval search.

### Staged implementation

1. Implement interval projection and exhaustive no-dominance search.
2. Differentially validate on tiny generated meshes.
3. Add exact coverage-aware dominance with debug shadow checks.
4. Add A* lower bounds and certified termination.
5. Add arena/workspace reuse.
6. Benchmark against candidate 1 at scale and retain both if their regimes
   differ materially.

## Candidate 3: TRA* incumbent plus exact proof

### Idea

Keep the current prepared TRA* as a fast feasible-path generator. Feed its path
cost into candidate 1 or 2 as an upper bound. The exact engine prunes any state
whose lower bound cannot improve that incumbent. It returns the TRA* path only
after the proof frontier is exhausted or its minimum lower bound reaches the
incumbent cost.

This hybrid preserves the useful work already in the repo without confusing a
good guess with a certificate. It also makes alternative incumbent generators
ablatable: direct visibility, current TRA*, Polyanya, greedy portal-center A*,
and no incumbent.

### Correctness

Any walkable incumbent is an upper bound. Pruning is exact only for states with
`lower_bound >= incumbent_cost` under the reviewed comparison policy. A timeout
cannot return "exact" unless the lower-bound gap is closed; it may return an
explicit bounded result from a separate API.

### Implementation and instrumentation

- Factor current TRA* query code into a private `TraStarIncumbent` helper in
  `src/algorithms/tra_star.rs`.
- Let candidate 1/2 accept an optional internal incumbent without changing the
  public exact API.
- Count incumbent time, incumbent cost gap versus optimum, states pruned by
  upper bound, proof time, and cases where incumbent was already optimal.
- Add an ablation runner to `benches/baseline.rs` rather than separate public
  builders for every combination.

### Gates

- exact results must remain identical to proof search without an incumbent;
- median total query time improves at least 15% on corridor/slalom families;
- no family regresses more than 5%; otherwise enable only under a deterministic
  size/shape rule selected on training seeds and confirmed on holdout seeds;
- incumbent generation must consume less than 20% of final total time at the
  geometric mean;
- it must prune at least 25% of exact-engine expansions in the family where it
  is enabled.

If these gates fail, keep only direct visibility as the incumbent. It is almost
free and certifies the most important open-path fast case.

## Candidate 4: exact separator hierarchy

### Idea

Recursively partition the cell graph into balanced regions. For each region,
retain boundary portal endpoints/turn nodes and precompute exact distances
between them inside the region. A query connects start and goal to their local
region boundaries, runs A* on a hierarchy overlay, and recursively unpacks
shortcut witnesses to a legal polyline.

Unlike centroid HPA*, shortcut weights are exact intra-region distances and
every shortcut stores a witness or a reproducible exact subquery. The hierarchy
changes search scale, not path quality.

### Correctness and implementation

Exactness follows if every path leaving a region crosses a retained boundary
state and every shortcut equals the exact internal distance for its boundary
states. Continuous portal crossings make a naive endpoint-only separator
insufficient; use candidate-1 turn nodes or candidate-2 boundary interval
functions. The latter is more compact but substantially harder.

- Add `src/algorithms/navmesh_separator_hierarchy.rs` after one exact base
  engine is stable.
- Builder parameters should be internal during research: target region cells,
  maximum boundary states, and base-engine choice.
- Record region depth, balance, boundary states, shortcut count/bytes, overlay
  expansions, unpack work, and build time.

### Failure regimes and gates

Open checkerboard-like partitions can have huge separators. Small meshes waste
preprocessing. Dynamic updates invalidate many ancestors. Endpoint overlays can
dominate local queries.

Keep only if at 4,096+ cells:

- exact differential validation is perfect;
- median query is at least 2x faster than the exact base engine;
- p99 is at least 1.5x faster;
- prepared memory stays below 2x the base engine and below 512 MiB at the
  largest frozen mesh;
- build breaks even by `Q <= 256` for the target static workload;
- unpacking is less than 20% of query time.

## Candidate 5: bidirectional portal-interval cones

### Idea

Run rooted interval search simultaneously from start and goal. A certified join
occurs when forward and reverse states cover a common portal point or expose
mutually visible roots. The best join is an upper bound. Stop only when the sum
of minimum compatible frontier lower bounds cannot beat it.

This may halve effective corridor depth, but continuous-state joining is not the
same as bidirectional graph A*. A pair of scalar minimum heap keys is generally
too weak for termination because the best frontiers may be geometrically
incompatible.

Prototype it as a branch of candidate 2. Instrument pair compatibility tests,
join intervals, forward/reverse balance, incumbent improvement, and termination
slack. Keep only with zero oracle mismatches and at least 30% fewer expanded
states plus 20% lower latency on 256+-portal-depth cases. Revert if compatibility
testing consumes over 25% of query time or any family regresses over 10%.

## Candidate 6: explicitly bounded portal beam or spanner

### Idea

For callers with a hard budget, retain a sparse set of portal interval states or
static visibility edges while preserving a declared stretch target. Two possible
research forms are:

- a geometric spanner over portal-corner visibility nodes, retaining edges only
  when an existing route is at most `(1 + epsilon)` times the direct edge;
- interval beam search which keeps states by lower bound and angular coverage,
  reporting `incumbent_cost / frontier_lower_bound` as the achieved a posteriori
  bound when the budget expires.

The spanner can offer an a priori bound only if its construction proves stretch
over the complete exact graph. The beam offers only the runtime certificate
from its surviving complete lower-bound frontier; dropping states without a
replacement bound destroys that certificate.

Add a separate `BoundedNavmeshQuery`/result surface. Never reuse
`NavmeshSearchResult` in a way that hides suboptimality. Benchmark budgets from
50 us to 10 ms, achieved stretch, deadline hit rate, and memory. Keep only if
99.9% of frozen queries meet requested stretch, 100% report a valid conservative
certificate, and median latency improves at least 2x over the exact engine at a
1% requested bound.

## Low-risk engineering lane for current TRA*

These changes are valuable even if candidate 1 or 2 later replaces the engine.
Land them one at a time with exact path-shape/cost snapshots so they remain
ablatable.

### 1. Direct-visibility certificate

After endpoint validation, test `segment_is_walkable(start, goal)`. If true,
return `[start, goal]`; no other path can beat Euclidean distance. This is both
faster and globally exact for that query.

Keep if direct-query latency improves at least 50%, no non-direct family
regresses over 3%, and all semantics match.

### 2. Remove repeated connectivity and sorting

Preprocess component IDs. Let query return compatible start/goal cells without
a BFS. Sort/deduplicate adjacency once in the builder and iterate borrowed
slices during search. Preserve deterministic tie-breaking explicitly.

Keep if BFS-phase time or total latency improves at least 10% on 1,024-cell
branching meshes and memory grows by less than 8 bytes per cell plus component
metadata.

### 3. Dense directed portal indexing

Assign stable `PortalId`s and store adjacency records `{to_cell, portal_id}` in
CSR. A corridor then resolves the exact chosen portal without a `BTreeMap`.
Represent duplicate cell-pair portals separately rather than first-wins.

Keep if preprocessing or corridor materialization improves at least 15% on
4,096-cell meshes and the representation uses less memory than the current
tree plus per-cell portal copies.

### 4. Generation-stamped query workspace

Reuse `seen`, parent, label, and heap allocation across queries. Clear entries
logically with a generation counter; handle counter wrap by one full reset.
Offer thread-local or caller-owned workspaces instead of one shared mutex.

Keep if warm query allocation count reaches zero after workspace creation and
median improves at least 10% at 256+ cells. Four-thread throughput must not fall.

### 5. Canonical ordered-portal funnel

Orient every portal left/right relative to corridor traversal and implement a
linear apex/left/right funnel for a fixed corridor. Keep the existing global
walkability validation as a safety check. Differentially compare cost against
an exhaustive continuous solver for tiny corridors.

This yields the exact shortest path inside a valid simple corridor if the
orientation and portal sequence satisfy the funnel assumptions. It still does
not select the globally best corridor.

Keep if fixed-corridor cost never worsens, oracle agreement is perfect, and
funnel/refinement phase median improves at least 30%. Remove coordinate descent
only after equivalence is established.

### 6. Delete or repurpose midpoint caches

Benchmark direct midpoint computation against every retained cache under cold,
hot, scan, capacity-thrash, and 1/2/4/8-thread traces. If caches do not save a
more expensive future transition object, deprecate them rather than tune them.

Keep a cache variant only if it improves warm-query geometric mean at least 15%,
never regresses cold queries over 5%, reaches at least 3x throughput at four
threads, and its retained byte cost is reported. Otherwise compute midpoints
directly. If candidate 2 later caches interval successor templates, give that
object a new name and policy; do not imply midpoint benchmark evidence transfers.

## Benchmark protocol

### Competitors

Every exact experiment compares:

- current `TRAStarBuilder`;
- current policy-profile descendant;
- `Polyanya`;
- `TAStar`;
- `ChannelSearch` as the fast non-exact corridor baseline;
- candidate-0 oracle where its size is tractable;
- candidate 1 and candidate 2 once available.

The same process, CPU affinity, power state, compiler profile, and commit must
produce a comparison. Checked-in artifacts from different timestamps are
context, not a statistical head-to-head.

### Metrics

Capture:

- preprocess wall time and peak allocated bytes;
- cold, warm, and steady-state query median, confidence interval, p95, and p99;
- end-to-end `build + Q * query` for the stated query counts;
- throughput and latency under 1/2/4/8 threads;
- found/no-path, recomputed cost, relative oracle error, path point count;
- endpoint-location cells tested;
- connectivity, topology-search, geometry, funnel/reconstruct, and validation
  phase times;
- expanded states/cells, generated states, relaxed edges, heap pushes, stale
  pops, peak frontier;
- segment tests, cell edges considered, point-location calls, portal crossings;
- prepared bytes, workspace bytes, peak query bytes, and allocation count;
- cache hits/misses/evictions only for candidates that actually cache.

`visited_nodes` remains for API compatibility but is not comparable between
cell BFS, triangle Polyanya, visibility nodes, and interval states. Reports must
name the underlying unit.

### Statistical and selection discipline

- Freeze generator seeds before tuning.
- Split generated cases by seed into training and holdout sets.
- Use at least 30 independent Criterion samples after warmup for microbenchmarks
  and at least five process-level repetitions for p95/p99 trace claims.
- Treat confidence intervals overlapping a keep threshold as inconclusive and
  rerun; do not round into a win.
- Report per-family results and geometric means. Never hide a catastrophic
  family behind an overall average.
- Require two clean runs on the holdout corpus before promotion.
- Keep correctness and performance commits separate where practical.

## Recommended implementation order

1. Freeze the exact domain and build candidate 0 plus the discriminator pack.
2. Add diagnostics and phase timing to current TRA* without changing behavior.
3. Land direct visibility, pre-sorted CSR adjacency, component labels, and
   workspace reuse as independent changes.
4. Implement candidate 1 conservatively with all turn nodes and exact Dijkstra.
5. Add overlay A*, geometry indexing, and compact CSR through ablations.
6. Implement the exhaustive no-dominance form of candidate 2 and prove it
   against candidate 0.
7. Optimize candidate 2 dominance and decide candidate 1 versus 2 by measured
   mesh regime rather than by one global winner.
8. Add the certified TRA* incumbent to the winning exact engines.
9. Explore separator and bidirectional branches only after 4,096-cell evidence
   shows the base engine's actual limit.
10. Add a bounded API only when its certificate can be represented honestly.

## Final recommendation

The highest-value next packet is not another descendant of
`WaypointCostAwareCache`. It is the exactness discriminator and portal-corner
oracle, immediately followed by a prepared portal-corner visibility graph. That
path is implementable with Condor's existing `f64` geometry, prepared-builder
contracts, and benchmark machinery, and it creates a real global-optimality
certificate for repeated static-navmesh queries.

Develop rooted portal-interval A* beside it as the scale challenger. Preserve
current TRA* as a fast incumbent and compatibility surface until the new engine
wins the frozen corpus. This yields three useful outcomes even if no single
candidate dominates: a trustworthy oracle, a strong repeated-query exact
engine, and a genuinely different continuous-state algorithm for large meshes.
