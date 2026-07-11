# Weighted Grid: Exact Search Research Plan

## Scope

This proposal is derived only from Condor's repository code, fixtures, tests,
loop artifacts, and captured reports. It does not rely on web research.

The target is the static, four-connected `Grid` contract:

- a move pays the positive `usize` traversal cost of the destination cell;
- the start costs zero;
- blocked cells are absent from the graph;
- addition is checked, so an overflowing route is not representable;
- returned paths must be walkable and carry the exact optimal cost;
- path shape is not canonical when several paths have equal cost.

The current reference implementation is `Dijkstra` in
`src/algorithms/dijkstra.rs`. It uses a duplicate-insert `BinaryHeap`,
`Vec<Option<usize>>` distance and parent arrays, and `Grid::neighbors4`, which
allocates a small `Vec<Point>` for every settled node. It is intentionally a
good correctness oracle, but its search loop crosses the point/index boundary
several times per edge and allocates all scratch state for every query.

This plan keeps that baseline available until every replacement passes the
same exact-cost contract. The most promising work is not one monolithic
rewrite: it is an index-native core, interchangeable integer priority queues,
and specialist exact solvers selected by workload shape.

## Current evidence

The canonical weighted pack in
`fixtures/weighted_benchmark_scenario_pack_v0.toml` has six deterministic
scenarios. The captured baseline is:

| Scenario | Cells | Dijkstra slope | Dijkstra settled | A* slope | A* settled |
| --- | ---: | ---: | ---: | ---: | ---: |
| `weighted-detour-7x3` | 21 | 0.78 us | 17 | 0.54 us | 9 |
| `weighted-gap-wall-9x9` | 81 | 1.96 us | 50 | 1.56 us | 33 |
| `weighted-terrain-bands-12x12` | 144 | 5.47 us | 144 | 4.98 us | 100 |
| `weighted-ridge-bands-24x24` | 576 | 26.07 us | 513 | 8.23 us | 164 |
| `weighted-warehouse-lanes-24x18` | 432 | 15.14 us | 360 | 16.20 us | 301 |
| `weighted-comb-trap-20x10` | 200 | 5.82 us | 152 | 7.04 us | 143 |

These numbers support several conclusions:

1. Search effort matters: A* wins decisively on ridge bands by settling 164
   rather than 513 nodes.
2. Per-node machinery also matters: Dijkstra wins warehouse and comb despite
   settling more nodes. The warehouse diagnostic reports about 42.05 ns per
   Dijkstra-settled node versus 53.81 ns per A*-settled node.
3. The six-scenario pack is an excellent smoke and family discriminator, but
   it is too small to choose between heap organizations or preprocessing
   strategies.
4. The 32-scenario story weighted lab already provides same-map multi-query
   groups (`story-weighted-bands` and `story-weighted-traps`). Its checked-in
   Dijkstra report may need a fresh Criterion capture before runtime claims;
   its exact-cost fixtures are useful immediately.
5. A* tuning artifacts show that warehouse and comb are different failure
   modes. A Dijkstra successor should not be evaluated solely by whether it
   repairs either A* loss.

## Ranked candidates

| Rank | Candidate | Intended role | Confidence | Main discriminator |
| ---: | --- | --- | --- | --- |
| 1 | Index-native adaptive integer Dijkstra | Default online exact solver and faster oracle | high | lower time per relaxation without changing settled set |
| 2 | Bidirectional radix Dijkstra | Long point-to-point weighted queries | medium-high | smaller combined search ball on large maps |
| 3 | Reverse distance field | Static map, repeated queries to one/few goals | high for its workload | preprocess once, near-linear path extraction |
| 4 | Exact portal/separator hierarchy | Static weighted maps with many arbitrary queries | medium | reduce query graph while preserving cell-level optimality |
| 5 | Delta-frontier / cost-plane wavefront | Huge grids or batch/parallel execution | exploratory | exploit broad equal-distance work instead of heap ordering it |

Candidates 1 and 2 are the first implementation wave. Candidate 3 should run
in parallel conceptually with the existing `PreprocessedGridBuilder` lane.
Candidate 4 is a deliberate, larger prepared-search experiment. Candidate 5
is a wild-card branch and must earn its complexity on new scale fixtures.

## Candidate 1: index-native adaptive integer Dijkstra

### Hypothesis

The baseline spends a material fraction of runtime outside priority ordering:
allocating `neighbors4`, converting `index -> Point -> index`, repeatedly
checking public grid APIs, encoding dense state as `Option`, and allocating
scratch vectors on each query. Removing those costs should improve every
weighted family. Once the loop is index-native, a monotone integer queue can
outperform the general `BinaryHeap` as maps grow.

### Correctness and optimality contract

This remains ordinary label-setting Dijkstra over positive integer edges.
Nodes are settled in nondecreasing `cost_so_far`; a goal is final when popped
with its current best label. Duplicate entries may be skipped, or a queue may
support decrease-key, but neither changes the proof.

Required edge cases:

- a single edge with cost `usize::MAX` remains a valid found path;
- a multi-edge sum that overflows is ignored exactly as today;
- start equals goal returns cost zero and one visited node through the existing
  `SearchResult` convention;
- blocked/out-of-bounds/reachability behavior remains unchanged;
- equal-cost alternatives need not reproduce the baseline path shape.

Do **not** use `usize::MAX` alone as the unreached sentinel because it is a
valid distance. Use a separate discovered bitset/byte array, or preserve
`Option<usize>` until a measured representation replaces it safely.

### Implementation shape

1. Add crate-private index traversal helpers in `src/grid/mod.rs`:
   - `for_each_neighbor4_index(index, |neighbor_index, entry_cost| ...)`, or
   - `neighbor_indices4(index) -> [Option<usize>; 4]` plus
     `traversal_cost_by_index`.
   The callback form avoids constructing a `Vec` or temporary `Point`s. It must
   preserve left, right, up, down order if deterministic ties are desired.
2. Refactor `src/algorithms/dijkstra.rs` into one generic internal engine:
   `search_with_frontier<F: MonotoneFrontier>(...)`.
3. Keep `Dijkstra` and its public name as the stable binary-heap oracle during
   the experiment. Add candidate types only when their reports can distinguish
   them, for example `RadixDijkstra` and `BucketDijkstra`.
4. Add `DijkstraWorkspace` with distance, parent, discovered/settled epoch
   arrays, frontier storage, and path scratch. A public or crate-private
   `search_with_workspace` enables warm-query measurement without forcing the
   stateless `Pathfinder` trait to change. Epoch tags allow logical clearing;
   wraparound must trigger a physical clear.
5. Implement two integer frontiers with no new dependency initially:
   - a monotone radix heap keyed by `usize`, with `usize::BITS + 1` buckets;
   - a circular Dial queue when the maximum walkable entry cost and useful
     distance window are small.
6. Select conservatively:
   - binary heap for tiny maps or extreme/sparse key ranges;
   - Dial only when `max_cost * active_window` cannot create unreasonable
     empty-bucket scans or memory;
   - radix heap otherwise.
   Start with explicit candidate types. Add automatic dispatch only after the
   benchmark matrix produces stable breakpoints.

Likely files:

- `src/grid/mod.rs`: index-native neighbor/cost access;
- `src/algorithms/dijkstra.rs`: shared engine, diagnostics, retained baseline;
- `src/algorithms/radix_dijkstra.rs`: radix frontier/candidate, if separation
  keeps the baseline readable;
- `src/lib.rs` and `src/algorithms/mod.rs`: candidate exports;
- `tests/weighted_cost_fixture_pack_v0.rs` and
  `tests/weighted_correctness_fixture_pack_v0.rs`: shared candidate matrix;
- `benches/baseline.rs`: cold and workspace-reuse lanes;
- `examples/capture_benchmark_report.rs`: capture names.

### Instrumentation

Add a small `DijkstraDiagnostics` and `Dijkstra::inspect` surface analogous to
the useful A* inspector, without enabling counters in normal search:

- frontier pushes, pops, stale pops, peak length;
- relaxation attempts and accepted relaxations;
- settled nodes;
- maximum settled key and maximum entry cost observed;
- radix redistributions and entries redistributed;
- Dial empty-bucket advances and maximum bucket occupancy;
- scratch capacities before/after and epoch physical clears.

The decisive derived metrics are ns/settled node, ns/relaxation, stale-pop
rate, bytes/cell of scratch, and queue-specific work per settled node.

### Risks and failure regimes

- Current maps are so small that `BinaryHeap` can win by having less dispatch
  and setup code.
- Dial degenerates when costs are huge or keys have large gaps. The existing
  `usize::MAX` fixture explicitly prevents assuming a small cost alphabet.
- A radix heap relies on monotone popped keys; an implementation error in
  redistribution can silently violate optimality.
- Workspace reuse needs an explicit grid-size reset contract and cannot retain
  stale parents or discovery bits.
- Making index helpers public prematurely would enlarge the `Grid` API for an
  internal optimization.

### Keep/revert thresholds

Hard gate: exact result parity on all weighted/uniform correctness fixtures,
overflow cases, and deterministic differential tests.

Keep the index-native core if it:

- improves weighted-pack geometric-mean runtime by at least 15%;
- improves the fresh story/scale geometric mean by at least 20%;
- has no scenario regression above 5% outside overlapping Criterion noise;
- does not increase cold-search peak scratch by more than 8 bytes/cell.

Keep radix or Dial as a distinct/default candidate only if it adds at least
10% over the index-native binary heap on its declared workload. Otherwise keep
the generic core and revert the queue complexity. A specialist may remain
explicit even if it is not the default.

## Candidate 2: bidirectional radix Dijkstra

### Hypothesis

For distant point-to-point requests on larger grids, two cost balls should
settle fewer cells than a single source-to-goal ball. Integer queues and the
index-native loop should keep the second frontier's overhead low.

### Correctness and optimality contract

Destination-cell costs make the grid graph directed even though movement is
geometrically symmetric. For original edge `u -> v`, the cost is `cost(v)`.
Therefore:

- forward relaxation from `u` to `v` adds `cost(v)`;
- reverse relaxation from `v` to predecessor `u` adds `cost(v)`, not
  `cost(u)`;
- `reverse_distance[x]` then equals the original cost from `x` to the goal;
- a meeting at `x` has cost `forward[x] + reverse[x]` with no correction.

Maintain the best complete connection found across a shared settled vertex or
a crossing edge. Stop only when the minimum live forward key plus minimum live
reverse key is at least that incumbent. Reconstruct the forward parent chain
to the meeting point and the reverse successor chain to the goal.

This directional accounting needs focused asymmetric-cost tests; treating the
graph as undirected would return plausible but wrong paths.

### Implementation shape

- Add `src/algorithms/bidirectional_dijkstra.rs` using two instances of the
  Candidate 1 frontier and workspace halves.
- Share the crate-private index neighbor iterator. Reverse traversal has the
  same geometric neighbors but uses the current cell's entry cost.
- Expose `BidirectionalDijkstra` through `src/algorithms/mod.rs` and
  `src/lib.rs` only after the exact weighted test matrix passes.
- Consider a later portfolio dispatcher, never a hidden heuristic at first:
  use bidirectional search only above measured cell-count and Manhattan-span
  thresholds.

### Instrumentation

- forward/reverse settled, pushes, stale pops, and peak frontier;
- incumbent updates by vertex versus crossing edge;
- first-connection cost and final incumbent cost;
- stop-bound slack;
- combined settled share of walkable cells;
- reconstruction meeting index and path-cost recomputation.

### Risks and failure regimes

- Small maps pay almost twice the setup cost.
- Narrow corridors and nearby endpoints offer little search-volume reduction.
- Highly asymmetric costs can make one direction much broader than the other;
  alternating one pop per side is inferior to expanding the smaller minimum
  key/frontier according to a measured policy.
- Incorrect early termination is the largest correctness risk.
- Two dense workspaces raise memory pressure.

### Keep/revert thresholds

Keep as a specialist if, on maps of at least 128x128 with endpoint span at
least half the map diameter, it:

- returns exact cost on every differential case;
- reduces combined settled nodes by at least 35% and runtime by at least 25%
  versus index-native one-way Dijkstra;
- stays within 10% of one-way runtime on its declared dispatch boundary;
- uses no more than 2.25x the one-way scratch bytes.

Promote an automatic dispatcher only after a held-out corpus misroutes fewer
than 5% of requests to a solver that is over 10% slower. Otherwise expose both
algorithms and leave selection to callers.

## Candidate 3: reverse distance field

### Hypothesis

The story weighted lab has 16 queries per map family. When many requests share
one goal, reverse Dijkstra can build the exact cost-to-goal field once. Each
subsequent query follows a strictly valid Bellman successor to the goal and
avoids another global search.

### Correctness and optimality contract

Build `distance_to_goal` by reverse relaxation. At a settled cell `v`, each
walkable predecessor `u` receives candidate
`traversal_cost(v) + distance_to_goal[v]`. For query start `s`, choose a
neighbor `v` satisfying:

`distance_to_goal[s] = traversal_cost(v) + distance_to_goal[v]`.

Storing one successor during preprocessing avoids query-time scanning and
gives an optimal path. Unreachable cells have no distance/successor. The field
is valid only for the immutable grid snapshot and its specific goal.

### Implementation shape

- Extend `src/preprocessed_grid.rs` with
  `ReverseDistanceFieldBuilder { goal }` and `ReverseDistanceField`.
- Implement `PreparedGridSearch`; reject requests whose goal differs from the
  prepared goal with an explicit error/result policy decided before coding.
  A goal-bound prepared trait may be cleaner than pretending arbitrary goals
  are supported.
- Store the owned `Grid`, `Vec<Option<usize>>` or distance+validity bits, and a
  compact successor direction (`u8`; four directions plus none).
- Use the Candidate 1 radix engine for preprocessing.
- A multi-goal cache descendant may hold a bounded map from goal index to
  fields, but it is a separate experiment with explicit memory accounting.

Likely validation files are
`tests/preprocessed_grid_multi_query_v0.rs`, a new focused weighted prepared
test, `examples/capture_preprocessed_grid_multi_query_report.rs`, and
`benches/baseline.rs` prepared build/query lanes.

### Instrumentation

- build time, settled nodes, peak frontier, bytes/cell;
- query time, extracted steps, successor validation failures;
- total time for 1, 2, 4, 8, 16, 32, 64, and 256 queries;
- break-even query count against online A*, one-way Dijkstra, and Candidate 2;
- cache hit rate and eviction cost only for a later multi-goal variant.

### Risks and failure regimes

- One-off or mostly distinct-goal workloads never amortize the field.
- A full `usize` distance plus parent/successor state is memory-heavy on huge
  maps.
- Grid mutation invalidates every field; cloning the grid makes this safe but
  makes build cost and ownership explicit.
- `PreparedGridSearch` currently implies arbitrary `SearchRequest`s, so the
  goal-bound contract must not fail silently.

### Keep/revert thresholds

Keep if query extraction is at least 5x faster than the best online exact
solver, build-plus-query breaks even by 16 same-goal queries on at least 75% of
large story/scale groups, and storage stays at or below 16 bytes per grid cell
excluding the already-owned grid clone. A multi-goal cache must demonstrate a
measured hit rate above 80% and break even including eviction bookkeeping.

## Candidate 4: exact portal/separator hierarchy

### Hypothesis

Weighted maps often contain large locally repetitive regions: bands, warehouse
lanes, rooms, and broad open terrain. Partitioning the grid into binary-shaped
tiles (start with 16x16, then ablate 8 and 32) and preserving exact boundary
distances can answer arbitrary static-map queries on a much smaller graph.

This is not the current uniform HPA* adapter. Its abstract edges must encode
exact weighted intra-tile distances, and query refinement must recover an exact
cell path.

### Correctness and optimality contract

For every tile, identify each walkable boundary cell that crosses to another
tile as a portal vertex. Precompute exact directed shortest paths between all
portals within that tile under destination-entry costs. The abstract graph
contains:

- directed intra-tile portal distances;
- exact cross-tile cell edges;
- query-time exact connections from start/goal to portals in their tiles.

An abstract shortest path is then a concatenation of exact cell paths and is
globally exact. Portal pruning, run coalescing, or representative entrances are
not allowed unless a proof or differential oracle shows they preserve every
optimal crossing. The first version should retain all boundary crossing cells,
even if its graph is larger.

### Implementation shape

- Add a weighted descendant in `src/preprocessed_grid.rs` or a dedicated
  `src/weighted_hierarchy.rs` implementing `PreprocessedGridBuilder` and
  `PreparedGridSearch`.
- Reuse Candidate 1 for tile-local all-portals searches.
- Store compact path witnesses or enough predecessor data to refine each
  chosen abstract edge without rerunning a global search.
- Use power-of-two tile sizes so index-to-tile operations can use shifts/masks
  after row/column normalization; grid dimensions themselves remain exact.
- Add directed-cost boundary tests and compare every result with baseline
  Dijkstra on exhaustive small grids.

### Instrumentation

- build time split into partition, portal discovery, local search, and witness
  storage;
- portals/tile, abstract vertices/edges, witness bytes, and bytes/walkable cell;
- query local-connection time, abstract settled vertices, refinement time;
- break-even query count and total build+N-query time;
- ablations for tile size 8/16/32, all portals versus any proven compression,
  eager witnesses versus local rerun during refinement.

### Risks and failure regimes

- Open tiles can have many boundary portals and quadratic local distance
  matrices.
- Checkerboard obstacles or noisy costs destroy compression.
- Exact witness storage can dominate the grid itself.
- Preprocessing can lose to online A* for the repository's current sizes, as
  the existing prepared-grid document already warns for uniform HPA*.
- Any entrance coalescing shortcut risks converting this into an approximate
  algorithm without saying so.

### Keep/revert thresholds

Keep the exact hierarchy only if it has zero cost mismatches, is at least 2x
faster per query than online A* on qualifying 128x128+ multi-query maps,
breaks even including build by 64 arbitrary queries, and stays below 32 bytes
of index/witness data per walkable cell. It may remain a specialist if noisy
maps fall back cleanly. Revert portal compression before weakening exactness.

## Candidate 5: delta-frontier / cost-plane wavefront

### Hypothesis

Large weighted grids can expose broad fronts of nodes whose distances fall in
the same small interval. Instead of globally ordering every node, process a
distance window of width `delta`, repeatedly close all light edges within the
window, then emit heavy-edge relaxations to later windows. A single-threaded
version tests the work-shaping idea; a scoped parallel or batch version is
justified only if frontiers are large enough.

An alternative small-cost branch represents active cells in circular distance
planes with bitsets. Four shifted bitsets generate geometric candidates, while
cost-class masks route them to later planes. This is intentionally a wild
experiment aimed at very large grids with a tiny cost alphabet.

### Correctness and optimality contract

All edge costs stay positive. A bucket/window is complete only after no light
edge can add or improve a node in that same window; heavy relaxations are then
safe to schedule later. A goal may terminate the search only when every window
with a lower possible distance is closed. Duplicate concurrent relaxations
must resolve to the minimum distance. The bitset variant must still preserve
per-cell parents or reconstruct from final distances.

### Implementation shape

- Prototype behind a new `DeltaDijkstra` candidate module, not inside the
  baseline.
- Start single-threaded with vectors of indices per window and deterministic
  reduction. Add parallelism only after this beats the radix core in useful
  work or exposes frontiers large enough to amortize synchronization.
- For cost planes, preprocess walkability and one bitset per common cost class;
  fall back when distinct cost count or maximum cost exceeds a measured limit.
- Keep `delta` explicit for ablation (`1, 2, 4, 8, 16, 32`); do not introduce a
  self-tuning policy before stable data exists.

### Instrumentation

- windows processed and reprocessed;
- light/heavy relaxation counts;
- duplicate relaxations and successful reductions;
- active nodes per window (mean, p95, max);
- bitset words touched versus useful cell updates;
- synchronization time and worker utilization for any parallel descendant.

### Risks and failure regimes

- Current sub-600-cell canonical scenarios cannot amortize the machinery.
- Poor `delta` causes repeated work or restores near-heap ordering indirectly.
- Sparse obstacles make whole-word bitset scans wasteful.
- Parent updates and deterministic path extraction complicate parallelism.
- A new threading dependency is not justified until a single-threaded proof
  and scale evidence exist.

### Keep/revert thresholds

Do not judge this candidate on the six small scenarios except for correctness.
Keep a single-threaded candidate only if it beats radix Dijkstra by at least
20% on at least two independent 512x512+ small-cost families without losing by
more than 10% on the remaining qualifying families. Add parallelism only if it
delivers at least 1.8x over the single-thread version with two workers and 3x
with four workers on the same machine, including setup and reconstruction.

## Benchmark program

### Hard correctness gate

Every candidate runs:

- existing unit tests in `src/algorithms/dijkstra.rs`;
- `tests/weighted_cost_fixture_pack_v0.rs`;
- `tests/weighted_correctness_fixture_pack_v0.rs`;
- `tests/uniform_benchmark_correctness_fixture_pack_v0.rs` where applicable;
- the 32-scenario story weighted Dijkstra/A* exact-cost agreement test;
- exhaustive small grids up to a bounded size (for example 4x4) across
  deterministic obstacle and cost alphabets `{1, 2, 3}`;
- seeded differential grids at 8, 16, 32, 64, and 128 square dimensions,
  comparing found/not-found and cost to retained binary-heap Dijkstra;
- directed-entry-cost witnesses, start==goal, unreachable indexed/unindexed,
  cost `usize::MAX`, and checked-add overflow cases;
- path recomputation from returned steps, not only reported `Path::cost`.

No runtime win can waive this gate.

### Corpus additions for algorithm selection

Keep the canonical six frozen as smoke/discriminator cases. Add a separate
generated weighted scale pack so mechanism tuning does not distort the frozen
pack:

| Axis | Values |
| --- | --- |
| dimensions | 32, 64, 128, 256, 512, optionally 1024 |
| topology | open, gap walls, rooms/corridors, warehouse, comb, sparse islands |
| cost shape | all 1; `{1,2}`; `{1,4,8}`; bands; noisy 1..9; rare tolls; huge sparse tolls |
| obstacle density | 0%, 10%, 25%, 40% with reachable and unreachable pairs |
| endpoint span | local (<10%), medium (25-50%), long (>75% diameter) |
| query reuse | cold one-shot; same map; same goal; arbitrary 16/64/256-query batches |

Generate every case from tracked parameters/seeds in the existing scenario-pack
style. Do not use external corpora for this decision.

### Competitors

For online queries:

- retained baseline `Dijkstra`;
- index-native binary-heap Dijkstra;
- radix/Dial candidate;
- current `AStar`;
- bidirectional candidate.

For prepared/batch queries:

- online A* and best online Dijkstra candidate;
- `StaticPreparedGrid` pass-through;
- reverse distance field where goals match;
- exact portal hierarchy;
- build-only and build+N-query totals.

### Measurements

Capture at minimum:

- Criterion slope and confidence interval;
- found status, exact path cost, steps, and recomputed cost;
- settled nodes, relaxations, pushes/pops/stale pops, peak frontier;
- ns/settled and ns/relaxation;
- allocations and peak scratch bytes where a local allocator measurement can
  be added without contaminating Criterion;
- preprocess time, bytes/cell, query time, and break-even N;
- p50/p95/max across query groups, not just a geometric mean.

Separate three lanes because they answer different product questions:

1. **Cold `Pathfinder`:** includes all per-call allocations and is the public
   default experience.
2. **Warm workspace:** reuses capacity and measures the algorithmic hot loop.
3. **Prepared:** reports build, isolated query, and build+N totals.

Refresh reports on the same machine and commit candidate JSON alongside a
comparison Markdown artifact. Do not compare a fresh candidate with the
possibly seeded/stale story weighted timing report.

### Required ablations

- point-based neighbors versus index-native neighbors;
- `Option<usize>` versus distance+validity/epoch representation;
- cold allocation versus reusable workspace;
- binary heap versus radix versus Dial on the same core;
- stale duplicate insertion versus decrease-key only if decrease-key is
  independently implemented and measured;
- one-way versus bidirectional by endpoint span;
- reverse-field build/query totals by repeated-query count;
- hierarchy tile sizes 8/16/32 and witness strategies;
- delta values and, later, worker counts.

Change one mechanism per report. The prior A* artifacts demonstrate why a
broad comparator rewrite can preserve visited-node counts while regressing
every scenario.

## Implementation order

### Wave 0: evaluator and diagnostics

1. Add Dijkstra diagnostics behind a compile-time generic or separate inspect
   path so production search pays no counter branches.
2. Add the generated weighted scale pack and report capture support.
3. Re-capture current Dijkstra and A* on canonical and story weighted packs.
4. Add differential and overflow/path-recomputation tests.

### Wave 1: default online core

1. Add index-native grid traversal.
2. Refactor Dijkstra around the shared core while retaining the old behavior
   as a test oracle until parity is proven.
3. Measure dense state and workspace reuse independently.
4. Add radix, then bounded Dial; select with reports rather than intuition.

### Wave 2: specialist online search

1. Implement bidirectional search with directed reverse-cost tests.
2. Benchmark by dimension and endpoint span.
3. Expose explicitly first; add dispatch only if held-out thresholds hold.

### Wave 3: prepared exact search

1. Implement the fixed-goal reverse distance field.
2. Measure same-goal break-even on story and scale query groups.
3. Prototype the all-boundary-portal exact hierarchy.
4. Attempt compression only after the exact uncompressed version is an oracle.

### Wave 4: wild-card frontier experiments

1. Implement single-thread delta-frontier search.
2. Prototype cost planes only for tiny cost alphabets.
3. Add parallel execution only after frontier-width instrumentation justifies
   it.

## Promotion policy

The portfolio should end with workload-shaped choices rather than one declared
universal winner:

- tiny/cold query: whichever index-native heap has the lowest measured setup;
- general online exact query: radix/index-native Dijkstra or A*, selected
  explicitly by callers until a dispatcher is proven;
- large long-span query: bidirectional Dijkstra when its boundary holds;
- repeated fixed-goal query: reverse distance field;
- many arbitrary queries on a compressible static grid: exact hierarchy;
- huge small-cost batch: delta/cost-plane solver only if scale evidence holds.

An algorithm is promoted only with exact-cost parity, a declared workload,
fresh comparable reports, and a fallback. A failed threshold should revert the
candidate code while preserving its report and diagnostics in the existing
bakeoff artifact style.

## Recommended first packets

1. **`weighted-dijkstra-index-hotpath-v0`**: diagnostics, index neighbors,
   allocation ablation, no priority-queue change. This isolates the highest
   confidence mechanism.
2. **`weighted-dijkstra-radix-frontier-v0`**: radix and bounded-Dial candidates
   on the proven core, with extreme-cost fallback.
3. **`weighted-bidirectional-dijkstra-v0`**: exact directed reverse semantics,
   long-span scale evaluation.
4. **`weighted-reverse-distance-field-v0`**: fixed-goal prepared contract and
   same-goal amortization report.
5. **`weighted-exact-portal-hierarchy-research-v0`**: research packet before a
   build spec because witness memory and portal explosion are unresolved.

The immediate prime candidate is the index-native core plus radix frontier.
The strongest wildly different candidate is the reverse distance field for
goal-reuse workloads; it changes the unit of work from "search every request"
to "solve the map-goal pair once." Bidirectional Dijkstra is the best next
online family because it remains exact without relying on heuristic quality.
