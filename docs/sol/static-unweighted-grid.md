# Static unweighted grid: next algorithm research plan

## Scope and contract

This proposal targets the `SolverUseCase::StaticUnweightedGrid` recommendation,
which currently resolves to public `AStar` through `Pathfinder`. It is based only
on repository code, fixtures, tests, loop reports, and checked-in benchmark
artifacts. No web research is needed for the hypotheses below.

The product contract to preserve is:

- immutable rectangular grid during one query;
- four-way orthogonal movement;
- unit traversal cost for this solver-use-case, even though the current `AStar`
  implementation also supports weighted grids;
- either a valid shortest path, `NoPath`, or the existing validation error;
- deterministic behavior where tests require an exact unique path;
- no panic for a valid in-bounds grid;
- `start == goal` retains the current one-node path and visited-node semantics;
- `SearchStats::visited_nodes` remains meaningful and documented per algorithm.

An optimization must not silently weaken the broader weighted contract of the
existing `AStar`. Uniform-only machinery should therefore enter through an
explicit internal lane or a new public type until it has a safe O(1) way to know
that the grid is uniform. Promotion in `SolverPortfolio` is a separate decision
after the bakeoff, not part of the first implementation wave.

## What the repository already tells us

The current implementation in `src/algorithms/astar.rs` uses a duplicate-entry
`BinaryHeap`, dense `Vec<Option<usize>>` best-cost and parent arrays, Manhattan
distance, lower-heuristic equal-`f` tie breaking, goal-directed successor order,
and stale-pop filtering. The non-diagnostic search does not pay for the reverse
cost map used by `AStar::inspect`, but every query still initializes two
cell-count-sized optional arrays and performs several point/index conversions and
walkability lookups per edge.

The historical bakeoff is unusually useful:

- Goal-directed equal-`f` tie breaking changed density, warehouse, and gap-wall
  from broad searches to approximately one expansion per path step. Reversing
  that tie break restored catastrophic breadth, so it is part of the fast path.
- Goal-directed neighbor order improved every original scenario without changing
  visited-node counts.
- Rooms is the outlier: 4,000 A* visits, 1,854 stale pops, a peak frontier of
  722, mean heuristic slack 154.66, and 96.20% of visited nodes in the `17+`
  slack band.
- Replacing the duplicate heap with an indexed decrease-key frontier removed all
  stale pops and reduced the rooms frontier peak from 722 to 105, yet improved
  rooms by only about 3% and regressed every fast lane by roughly 47–79%. A
  general indexed heap is therefore not a prime candidate.
- `BidirectionalBfs` is robust on rooms but loses the other original slices.
- Current cardinal `JumpPointSearch` is a strong specialist on four original
  slices but still visits 4,000 nodes in rooms. Its scans stop after one cell on
  nearly every branch-heavy expansion. Relaxing that stop rule found much longer
  jumps but returned cost 472 instead of the required 400, so broad branch
  skipping is not a safe next move.
- `RectangularSymmetryReduction` cuts rooms to 934 visited nodes and has a real
  specialist shape, but per-query structural work leaves it behind the simplest
  frontiers on several maps.
- Checked-in community-derived reports show the opposite regime: current A*
  visits almost exactly `path_cost + 1` nodes on all four scenarios and is the
  clear runtime leader. Any replacement must preserve this extremely cheap
  aligned case.

The checked-in timing artifacts were captured in different waves and include
large run-to-run changes. They are evidence about failure shape, not a license to
compare old absolute times. Every candidate decision below requires a fresh,
same-machine, same-commit comparison wave with confidence intervals.

## Ranked candidates

| Rank | Candidate | Kind | Main bet | Expected role |
| ---: | --- | --- | --- | --- |
| 1 | Bounded A* with broad-frontier escape | Hybrid | aligned maps finish before a small budget; rooms triggers a safer engine | best first experiment and plausible new default |
| 2 | Uniform monotone-bucket A* | Incremental/data structure | unit-cost Manhattan gives a tightly structured, monotone `f` stream | make the existing winning regime cheaper |
| 3 | Bit-parallel bidirectional wavefront | Wildly new engine | broad unweighted fronts are bit operations, not per-cell queue traffic | rooms/no-path fallback and standalone specialist |
| 4 | Prepared separator-landmark A* | New heuristic/preprocessed | room partitions can be represented by exact obstacle-aware lower bounds | repeated-query specialist with exact paths |
| 5 | Separator-contracted exact routing | Wildly new graph representation | articulation-like doors and wall gaps carry the true topology | ambitious prepared solver for rooms/mazes |
| 6 | Topology-gated portfolio dispatch | Policy | cheap map/query features can select existing proven specialists | low algorithm risk after measurement |

Ranks 1–3 should be developed as one coherent research program. The ideal
result is not necessarily one universal algorithm: a very small bounded A*
probe followed by a bit-parallel escape may dominate both halves of the current
evidence without asking a predictor to guess before doing useful work.

## Candidate 1: bounded A* with broad-frontier escape

### Idea

Run the current A* policy with a deterministic expansion budget derived from
the Manhattan lower bound. If it reaches the goal inside the budget, return the
ordinary A* result. If it exceeds the budget, abandon that state and run an
exact broad-frontier solver. Start with `BidirectionalBfs` as the control; replace
that fallback with candidate 3 if the bit-parallel engine succeeds.

The repository evidence makes this unusually testable. Density, warehouse,
gap-wall, comb, and all checked-in community-derived queries finish at or near
`Manhattan(start, goal) + 1` visits. Rooms does not. A budget such as
`max(64, k * (Manhattan + 1))`, with `k` ablated at 1, 2, 4, and 8, should let
the aligned cases finish while capping wasted work before a rooms fallback.

This is a hedge, not a heuristic guess. The probe is still useful work on the
common fast path, and its maximum loss is explicitly bounded on the fallback
path.

### Correctness and optimality

- If bounded A* finds a goal by popping it under the existing admissible,
  consistent heuristic and stale-entry rules, that path is optimal.
- If the budget is exhausted, discard the partial result and run an exact
  uniform-cost fallback from a clean state. The fallback result defines the
  answer, so switching cannot cause suboptimality.
- Do not return the first discovered goal; retain the current pop-goal rule.
- Initially reject or bypass non-uniform grids. Weighted A* remains exactly as
  it is.
- `visited_nodes` should report total work across probe and fallback. Add
  diagnostics that expose the split so benchmark analysis does not hide wasted
  probe work.

### Implementation shape

1. Refactor `src/algorithms/astar.rs` so the current loop accepts an internal
   `ExpansionBudget` and returns either `Complete(SearchExecution)` or
   `BudgetExhausted(AStarCheckpointStats)`. Keep `AStar.search` unlimited and
   behavior-compatible.
2. Add `src/algorithms/hedged_astar.rs` with an experimental
   `HedgedAStar { budget_policy, fallback }` implementing `Pathfinder`. Start
   with a fixed public/default policy and crate-private tunable constructors for
   benchmark ablations; avoid a permanently generic public configuration API
   before selection.
3. Export the candidate in `src/algorithms/mod.rs` and `src/lib.rs`, but do not
   change `src/solver_portfolio.rs` until it clears keep gates.
4. Add diagnostics fields: `probe_budget`, `probe_visited`, `probe_pushes`,
   `fell_back`, `fallback_visited`, `total_visited`, and `fallback_reason`.
5. Add candidate support to `examples/capture_benchmark_report.rs` and
   `benches/baseline.rs` under a stable name such as `hedged-astar-bidirectional`.
6. Add focused tests in `tests/hedged_astar_v0.rs`, and include it in the
   pathfinder matrices in `tests/correctness_fixture_pack_v0.rs` and
   `tests/uniform_benchmark_correctness_fixture_pack_v0.rs`.

The first version should deliberately restart the fallback. Reusing the forward
A* labels inside bidirectional BFS complicates its stopping proof and contaminates
the clean experiment. Only consider state reuse after the restart hedge wins.

### Risks and failure regimes

- Medium-difficulty maps may cross the budget just before A* would have solved,
  paying nearly two searches.
- A budget based only on Manhattan distance is small for geographically close
  endpoints separated by a long wall. Include a constant floor and explicitly
  add near-but-separated fixtures.
- `BidirectionalBfs` currently allocates four cell-count arrays. That setup cost
  can dominate small fallback queries.
- A single global `k` may not fit all map scales. Prefer a robust plateau over a
  highly tuned value.

### Instrumentation and ablations

- Budget multipliers `k = 1, 2, 4, 8`; constant floors `32, 64, 128`.
- Fallbacks: `Bfs`, `BidirectionalBfs`, candidate 3.
- Trigger alternatives: visited budget alone; visited plus stale-pop ratio;
  visited plus count of increasing `f` levels. Treat extra signals as ablations,
  not assumptions.
- Report fallback rate and wasted-probe share by family and difficulty bucket.
- Plot runtime against `probe_visited / (Manhattan + 1)` to find a stable knee.

### Keep/revert gate

Keep the restart hedge if it:

- has zero path/result/validation mismatches;
- improves rooms-family median runtime by at least 40% versus current A*;
- regresses no aligned community-derived or story-open-field scenario by more
  than 10% at the 95% confidence interval;
- improves the geometric mean across the full uniform corpus by at least 15%;
- never performs more probe expansions than the configured documented bound.

Revert if the winning budget depends on one named fixture, if more than 5% of
queries fall back after consuming over 75% of the eventual fallback work, or if
the aligned fast path loses more than the threshold.

## Candidate 2: uniform monotone-bucket A*

### Idea

Exploit facts that the generic `BinaryHeap` cannot encode cheaply. On a unit-cost
four-way grid with Manhattan heuristic, moving one cell changes `g` by `+1` and
`h` by `-1` or `+1`. Therefore `f = g + h` changes along an edge by exactly `0`
or `2`, and all reachable frontier keys share the start key's parity. With a
consistent heuristic, popped `f` is monotone.

Represent the open set as buckets indexed by `(f - initial_h) / 2`. Within one
`f` bucket, use a LIFO stack populated in goal-directed neighbor order. That
preserves the valuable depthward equal-`f` behavior without a comparison-heavy
heap. Stale entries remain allowed and are filtered through dense best costs.

For uniform grids, `g` is bounded by the number of reachable cells minus one.
Use dense integer sentinels plus a discovered bitset instead of
`Vec<Option<usize>>`; use a parent direction (`2` bits plus unseen/root states)
instead of a full `Option<usize>` parent. Compute neighbor indices directly and
update `h` by `±1` rather than reconstructing `Point` and recomputing two
`abs_diff`s for every accepted relaxation.

### Correctness and optimality

- Bucket extraction must always choose the smallest non-empty `f` bucket.
- Ordering within equal `f` cannot change optimality under an admissible,
  consistent heuristic.
- Stale entries must compare their stored `g` with the current dense best cost.
- Use checked arithmetic when deriving bucket indices. The uniform lane can use
  a compact distance type only when the cell count fits; otherwise fall back to
  `usize` or current A*.
- Never use this lane on a weighted grid. The current maximum-edge-cost A* test
  must continue to exercise the generic implementation.

### Implementation shape

1. Add an internal shared `UniformGridView` in `src/grid/mod.rs` with direct
   index accessors for walkability, cardinal neighbor indices, and uniformity.
   The robust design is to maintain a `non_unit_open_cost_count` in `Grid`,
   updating it in `set_cell` and `set_traversal_cost`, so `is_uniform_cost()` is
   O(1). Add mutation-transition tests, especially block/reopen of a custom-cost
   cell.
2. Add `src/algorithms/uniform_astar.rs` with `UniformAStar` and a crate-private
   `MonotoneBucketFrontier`. If the grid is not uniform, return a clear uniform
   contract error only if the public error surface is intentionally expanded;
   otherwise keep the type experimental and delegate to generic `AStar`.
3. Store parent direction in a byte initially. A packed representation is an
   ablation only after the byte version wins; bit packing can cost more CPU than
   it saves on these map sizes.
4. Share path reconstruction and request validation where that does not add
   indirection to the hot loop.
5. Add `UniformAStarDiagnostics`: bucket advances, non-empty bucket count,
   equal-`f` LIFO pops, stale pops, maximum active entries, dense arrays bytes,
   and fallback-to-generic count.
6. Wire `uniform-astar` into the benchmark and report examples, without changing
   the `AStar` public implementation during the experiment.

### Risks and failure regimes

- LIFO is not exactly the current heap's full `(f, h, g, index)` deterministic
  ordering. Unique-path tests are safe, but multi-path output shape may change.
- Many `f` levels could create sparse outer storage. Allocate buckets lazily or
  keep a growable contiguous range from `initial_h` to the highest seen key.
- Duplicate entries remain on rooms. This candidate targets comparison and
  allocation cost, not heuristic slack.
- Adding uniformity accounting to `Grid` affects a foundational type and must be
  tested across clone, parsing, builder edits, block/reopen, and equality.
- A custom decrease-key structure should not be combined into this first wave;
  C009 already showed its bookkeeping tax.

### Instrumentation and ablations

- Frontier only: existing arrays plus buckets.
- Dense costs only: heap plus integer-sentinel arrays.
- Direct-index neighbor loop only.
- Parent byte versus `Option<usize>`.
- LIFO versus an equal-`f` inner heap reproducing current tie order.
- Combined candidate. This factorial decomposition matters because a win may
  come from dense initialization rather than buckets.
- Count allocations and initialized bytes per query with a test-only allocator
  or explicit structure accounting.

### Keep/revert gate

Keep if correctness is exact, aligned-family geometric-mean runtime improves at
least 20%, no core scenario regresses over 10%, and peak auxiliary memory is no
larger than current A*. A rooms improvement is welcome but not required; rooms
is candidate 1/3 territory. Revert the bucket component if direct-index/dense
arrays explain the win and buckets do not add at least another 5%.

## Candidate 3: bit-parallel bidirectional wavefront

### Idea

Store each walkable row as chunks of `u64`. A BFS level expansion becomes:

- horizontal neighbors: `(frontier << 1) | (frontier >> 1)` with word-boundary
  carries and row-edge masks;
- vertical neighbors: OR the frontier words from the rows above and below;
- mask with walkable and `!visited` bits.

Run this from both endpoints, expanding the side with the smaller current bit
population. Stop only under a level-synchronous bidirectional shortest-path
proof. This turns the exact broad search that rooms needs into dense word
operations and sequential memory access rather than thousands of queue pushes,
point conversions, and branches.

For reconstruction, the first implementation should store one byte of distance
or parent direction per reached cell. A more radical ablation stores frontier
bitsets by level, then reconstructs backward by intersecting the previous level
with cardinal neighbors. The latter reduces writes during search but can retain
many bitsets on long paths.

### Correctness and optimality

- Each expansion is a complete BFS depth layer; never mix newly generated bits
  into the current layer.
- Bidirectional termination must use completed layer depths, not merely first
  incidental word intersection. The returned cost is the minimum
  `depth_start + depth_goal` among intersections discovered at the provably
  minimal combined depth.
- Reconstruction selects only a cardinal walkable predecessor at depth `d-1`.
- Partial final words must be masked so bits beyond grid width never become
  cells.
- This solver is uniform-only and must not silently accept weighted grids.

### Implementation shape

1. Add `src/algorithms/bitwave.rs` with `BitWaveBfs` and
   `BidirectionalBitWave` experimental pathfinders.
2. Add crate-private row-word access or build walkability words once per query.
   Measure both. For a prepared variant, store masks in a new
   `PreparedBitGridBuilder` under `src/preprocessed_grid.rs` or a dedicated
   module implementing `PreprocessedGridBuilder`/`PreparedGridSearch`.
3. Keep word-shift/carry helpers isolated and exhaustively unit tested for widths
   `1, 2, 63, 64, 65, 127, 128, 129`.
4. Add diagnostics: layers per side, words scanned, nonzero words, frontier
   population, intersections, bytes written for reconstruction, and time split
   between mask construction/search/reconstruction.
5. Wire both online and prepared forms into `benches/baseline.rs`; benchmark
   preprocess and query separately for the prepared form.

### Risks and failure regimes

- Sparse narrow searches scan many zero words unless active-word ranges or a
  nonzero-word index are maintained. Do not add that complexity before measuring
  the simple row-major version.
- Very long but one-cell-wide corridors favor ordinary queues or JPS.
- Bidirectional reconstruction bookkeeping can erase the bitwise search win.
- Endpoints in tiny maps will be dominated by mask setup. This is why the best
  product role may be candidate 1's fallback rather than a universal default.
- SIMD-specific code would complicate portability; start with portable `u64`
  operations and let the compiler vectorize.

### Instrumentation and ablations

- One-way versus bidirectional bitwave.
- Expand alternating sides versus smaller-population side.
- Online mask build versus prepared mask reuse.
- Parent byte versus depth arrays versus retained layer bitsets.
- Full-grid word scan versus active row range; only then active word range.
- Fallback-only use after bounded A* versus standalone.

### Keep/revert gate

For standalone keep: at least 2x faster than `Bfs` and 25% faster than
`BidirectionalBfs` on rooms/maze/no-path broad-front families, with no more than
2x current BFS auxiliary memory. For hybrid keep: combined bounded-A* + bitwave
must satisfy candidate 1's aligned regression gate and beat the bidirectional-BFS
fallback variant by at least 15% on fallback queries. Any layer/intersection
optimality mismatch is an immediate revert.

## Candidate 4: prepared separator-landmark A*

### Idea

Build a small set of topology-aware landmarks during preprocessing and store
exact BFS distances from each landmark to every walkable cell. At query time use
the maximum of Manhattan and the triangle lower bounds
`abs(distance(L, goal) - distance(L, node))` over selected landmarks.

The landmark selection should be derived from the grid, not random: doorway
cells, wall-gap endpoints, dead-end tips, farthest points within a component,
and representatives of large room boundaries are all candidates. Rooms has huge
Manhattan slack precisely because the heuristic cannot see mandatory door
detours; a landmark across a separator can encode that detour while remaining
admissible.

This is a prepared, repeated-query lane. It should not burden one-off `AStar`.

### Correctness and optimality

- Landmark distances are exact unit-cost BFS distances on the immutable prepared
  grid.
- `|d(L,g) - d(L,n)|` is a lower bound; the maximum of lower bounds and Manhattan
  remains admissible and consistent enough for ordinary reopen-safe A*.
- Unreachable landmark distances contribute no bound.
- Prepared maps own the grid snapshot, matching the existing immutable
  `PreparedGridSearch` contract.
- Query path cost must match BFS/A* exactly on every fixture.

### Implementation shape

1. Add `src/algorithms/landmark_astar.rs` with `LandmarkAStarBuilder` and
   `PreparedLandmarkAStar` implementing the contracts in
   `src/preprocessed_grid.rs`.
2. Reuse a single BFS scratch allocation while building `Vec<DistanceTable>`.
   Choose `u16` tables when the maximum finite distance fits and fall back to
   `u32`; reserve a sentinel for unreachable.
3. Start with deterministic farthest-point landmark selection over walkable
   components. Add doorway/separator candidates only as a measured selection
   ablation.
4. Query with a dense uniform A* core, ideally candidate 2, so heuristic gains
   are not masked by the generic heap.
5. Extend `PreprocessedGridMetadata` only if required; candidate-specific methods
   can expose `landmark_count`, `distance_bytes`, and build BFS visits without
   destabilizing the shared struct.
6. Add `tests/landmark_astar_v0.rs` for exactness, deterministic selection,
   disconnected grids, narrow integer fallback, and repeated queries.

### Risks and failure regimes

- Tables cost `landmarks * cell_count * 2–4` bytes.
- Poor landmarks add per-expansion heuristic loads without reducing breadth.
- Many goal changes are supported, but each heuristic evaluation touches all
  landmarks; cap the count and test vector-friendly layouts.
- Open fields already have exact Manhattan distance, so landmarks are pure
  overhead there.
- The current story pack repeats queries on a map, but benchmark scenarios own
  separate cloned `Grid` values; a prepared benchmark must group by `map_id` to
  measure true reuse.

### Instrumentation and ablations

- Landmark counts `2, 4, 8, 16`.
- Farthest-point, doorway, room-boundary, and mixed selectors.
- Array-of-tables versus per-cell interleaved distances.
- Manhattan-only, landmark-only, and maximum-combined heuristic.
- Build plus `Q` queries for `Q = 1, 4, 16, 64, 256`.
- Report mean/max heuristic slack using the existing A* reverse-distance
  inspection machinery on diagnostic-only runs.

### Keep/revert gate

Keep as a prepared specialist if rooms/maze query time improves at least 50%,
full story-grid query geometric mean improves at least 25%, open-field queries
regress no more than 15%, memory stays at or below 8 bytes per walkable cell for
the selected default, and build cost amortizes by 16 queries on at least two
repeated-query families. Do not promote if the result only wins with 16
landmarks and excessive memory.

## Candidate 5: separator-contracted exact routing

### Idea

Build a graph of topologically mandatory transitions rather than classifying
almost every open cell as a branch. Flood-fill locally open regions while
identifying narrow cut interfaces: single-cell doorways, short wall gaps,
corridor mouths, and articulation cells/edges in the grid graph. Contract each
region into an exact boundary-distance object. A query connects start and goal
to their region boundaries, searches the small separator graph, and reconstructs
exact intra-region paths.

This differs from current RSR. RSR decomposes empty rectangles and emits macro
edges; the proposed graph is driven by separators and connectivity, matching the
observed rooms pathology where the important information is which doors must be
crossed, not whether a cell has local degree three or four. It also differs from
the current `SubgoalGraph`, whose lazy all-pairs BFS among up to 64 obstacle
corners is explicitly correctness-first and falls back when corners are dense.

### Correctness and optimality

- Every contracted edge weight must equal an exact grid shortest distance
  between its boundary endpoints within the represented region.
- The abstract graph must preserve every possible crossing between regions; a
  separator may be compressed only when the equivalence proof holds.
- Query endpoint adapters must connect to every boundary state that could begin
  an optimal route, with exact local costs.
- Abstract Dijkstra/A* followed by exact stored predecessor reconstruction must
  yield the same cost as BFS.
- Begin with provably simple separators only: articulation vertices and bridges
  in the walkable graph, plus region boundaries produced by removing those
  separators. Short multi-cell portals are a later extension.

### Implementation shape

1. Add `src/algorithms/separator_graph.rs` with `SeparatorGraphBuilder` and
   `PreparedSeparatorGraph` on `PreprocessedGridBuilder`/`PreparedGridSearch`.
2. Preprocess the walkable grid graph with an iterative DFS to find articulation
   vertices and bridges without recursion-depth risk.
3. Build biconnected-region membership and a block-cut tree. Tree edges are
   mandatory separators; within each block, initially retain an exact local BFS
   adapter rather than over-compressing.
4. Query the block-cut path first. Search only blocks on that unique abstract
   path, stitching exact local paths through articulation cells. This alone can
   skip irrelevant rooms and dead ends.
5. Extend later to short portal separators and cache per-block boundary distance
   matrices when query volume justifies it.
6. Add a visual/debug artifact example that reports block count, articulation
   count, retained-cell fraction, blocks touched, and local BFS work.

### Risks and failure regimes

- Highly open grids may form one huge biconnected block and gain nothing.
- Rooms with wide doors may have few graph-theoretic articulations; short portal
  generalization is harder to prove.
- Exact local adapters can still dominate unless the abstract path prunes many
  regions.
- Preprocessing and reconstruction are substantially more complex than the top
  three candidates. This is a research branch, not the first implementation.
- Dense articulation chains require careful memory layout and iterative graph
  algorithms.

### Instrumentation and ablations

- Articulation-only block-cut tree.
- Add bridge edges (if not already captured by the decomposition).
- Cached versus query-local intra-block distances.
- Extend portals by widths 2, 3, and 4 only after articulation-only correctness.
- Report percentage of walkable cells in touched blocks and correlate it with
  runtime.
- Compare directly with RSR, HPA*, SubgoalGraph, JPS+, and prepared landmark A*.

### Keep/revert gate

Keep the articulation foundation if it preserves exactness, reduces touched
walkable cells by at least 60% on rooms/maze/dead-end families, and improves
prepared query runtime at least 30% over current A* after at most 32-query
amortization. Do not generalize portals if articulation-only coverage is rare
and the wider proof machinery would be fixture-specific.

## Candidate 6: topology-gated portfolio dispatch

### Idea

Condor already has complementary exact solvers: A*, BFS, bidirectional BFS, JPS,
RSR, and prepared variants. A cheap dispatch layer could select rather than
invent another universal search. Candidate 1 is a dynamic dispatch based on
actual A* progress. This candidate tests whether static topology and query
features can avoid even the probe cost.

Features must be deterministic and cheap: cell count, blocked density, Manhattan
distance, local degree histogram from a fixed sample, row/column run statistics,
start/goal component size when a reachability index exists, and straight-line
obstacle crossings. Use an explicit decision table, not an opaque learned model.

### Correctness and optimality

Every selectable solver must satisfy the same exact uniform contract. Selection
therefore changes performance only. Invalid requests must be validated once and
reported identically. Weighted grids must route to generic A* or be rejected by
the uniform portfolio boundary.

### Implementation shape

- Add `src/algorithms/static_grid_portfolio.rs` with
  `StaticGridPortfolio::inspect_choice` and a `Pathfinder` implementation.
- Keep feature extraction allocation-free and bounded; any whole-grid scan must
  be included in measured runtime.
- First choices should be only current A* and the winner of candidates 1–3.
  Adding all existing algorithms invites overfitting.
- Record chosen solver, feature vector, selection time, solver time, and oracle
  regret versus the fastest same-run competitor.
- Do not replace the compile-time recommendation catalog with general runtime
  dispatch unless the policy is stable across held-out families.

### Risks and keep gate

Static map labels can be wrong for individual endpoint pairs. Generator-specific
rules can accidentally memorize the corpus. Keep only if a frozen decision table
has under 10% geometric-mean regret to the per-query oracle on held-out seeds and
map sizes, beats current A* by 15% overall, and adds under 5% overhead to aligned
queries. Otherwise prefer the bounded dynamic hedge, whose wrong-choice cost is
explicitly capped.

## Benchmark program

### Competitors

Every uniform candidate wave should include:

- current `AStar` as the product baseline;
- `Bfs` and `BidirectionalBfs` as broad-frontier controls;
- `JumpPointSearch` as the current online grid-specialized control;
- `RectangularSymmetryReduction` as the rooms/structure specialist;
- candidate 2 `UniformAStar` once available;
- candidate 1 with both bidirectional and bitwave fallbacks;
- prepared competitors `HPAStarBuilder`, `JpsPlusBuilder`,
  `SubgoalGraphBuilder`, and the pass-through `StaticPreparedGridBuilder` for
  repeated-query experiments.

Do not compare prepared query-only time with online total time without also
showing preprocessing and amortized totals.

### Corpus

Use all existing uniform evidence:

- `fixtures/benchmark_scenario_pack_v0.toml`: density, rooms, warehouse,
  gap-wall, comb;
- `fixtures/community_benchmark_derived_scenario_pack_v0.toml`: four structured
  community-derived scenarios;
- `fixtures/story_grid_lab_pack_v0.toml`: grouped multi-query open-field,
  rooms/maze, and stress families, including `CONDOR_STORY_STRESS=1` in the
  authority run;
- `fixtures/atlas_scenario_pack_v0.toml`: tiny and larger external-map ingest;
- all uniform correctness fixtures and no-path fixtures.

Expand the corpus before selection with deterministic parameter sweeps rather
than one-off hand maps:

- rooms: partition spacing `6, 8, 12, 16`, gap width `1, 2, 3, 5`, endpoint
  pairs in same room, adjacent rooms, and opposite corners;
- density: multiple seeds and blocked ratios spanning sparse to near-disconnected;
- gap walls: centered and edge gaps, multiple alternating walls, and endpoints
  that are close geometrically but far topologically;
- warehouses: aisle/cross-aisle spacing sweep and endpoints both aligned and
  misaligned with aisles;
- mazes: one-cell and wider passages, many dead ends, and braid-like alternatives;
- open fields from `16²` through `512²`, with short/medium/long queries;
- unreachable components both with and without `GridReachabilityIndex`;
- awkward bit widths `63, 64, 65, 127, 128, 129` for candidate 3.

Freeze generation seeds in a new fixture pack before tuning. Split seeds and
parameter combinations into development and held-out authority sets. Never set
thresholds on the same five original scenarios alone.

### Metrics

Primary:

- Criterion median and slope estimate with confidence interval;
- geometric-mean runtime by family and across the authority corpus;
- path/result correctness and path validity;
- visited nodes, with algorithm-specific definition documented;
- peak and total auxiliary bytes;
- allocation count/bytes if practical.

Mechanism metrics:

- A*: pushes, pops, stale pops, peak frontier, `f` levels, heuristic slack;
- bounded hedge: trigger rate, probe work, fallback work, wasted-probe share;
- buckets: bucket advances, entries per `f`, stale entries, maximum bucket span;
- bitwave: layers, words scanned, nonzero-word ratio, population per side,
  reconstruction writes;
- landmarks: build BFS visits, table bytes, heuristic evaluations, slack
  reduction, landmark contribution rate;
- separator graph: build time, block/articulation counts, touched-block cells,
  local adapter work;
- portfolio: feature time, chosen solver, oracle regret.

Prepared experiments must publish:

- preprocess time and memory;
- cold first query;
- steady query median;
- total time for `Q = 1, 4, 16, 64, 256`;
- measured break-even query count versus online A* and the best online hybrid.

### Benchmark implementation

Extend `benches/baseline.rs` with a `uniform-candidates` pack filter or a
dedicated `benches/static_unweighted_candidates.rs` to keep authority runs
tractable. The latter is preferable once candidate count grows: it can group
algorithms by the same scenario and reduce missing Criterion directory failures
seen in the historical full-suite wave.

Extend `examples/capture_benchmark_report.rs` only with stable candidate slugs.
For ablations, use a dedicated research capture example so temporary parameter
names do not become permanent public artifact schema. Add a comparison report
that joins all candidates for one scenario in a single same-run table; pairwise
reports alone make portfolio ranking difficult.

Run at least three independent Criterion authority repetitions after warm-up,
randomize algorithm order between repetitions, pin the same build profile, and
retain raw estimates. If machine noise is large enough to reverse a decision,
the result is `inconclusive`, not a keep.

### Correctness matrix

Before performance selection, each candidate must pass:

- existing unit tests in its module;
- `tests/correctness_fixture_pack_v0.rs`;
- `tests/uniform_benchmark_correctness_fixture_pack_v0.rs`;
- `tests/public_invalid_input_boundaries_v0.rs`;
- `tests/grid_reachability_v0.rs`;
- community-derived and story-grid correctness tests;
- randomized small-grid differential tests against BFS for every start/goal
  pair, including unreachable pairs;
- exhaustive grids up to a feasible small size (for example all obstacle masks
  on `4x4`, excluding invalid endpoints) against BFS;
- path walkability, endpoint identity, and exact cost checks independently of
  the solver-reported cost.

Candidate 3 additionally needs property tests around word boundaries. Prepared
candidates need mutation-isolation tests proving the owned snapshot does not
change when the source grid is later edited.

## Recommended execution order

### Wave A: cheap hot-path facts

Implement candidate 2 as separately measurable ablations: direct-index neighbor
loop, dense cost/parent storage, then monotone buckets. This establishes how much
of current A* time is generic machinery and produces a fast probe core for the
hybrid. Do not alter the public `AStar` behavior yet.

### Wave B: bounded hedge with existing fallback

Implement candidate 1 with clean-restart `BidirectionalBfs`. Sweep only the
small budget matrix and freeze a robust region before expanding the corpus.
This is likely to deliver the first feature-complete improvement because all
required exact engines already exist.

### Wave C: bitwave fallback

Implement one-way bitwave for correctness, then bidirectional termination and
reconstruction. Compare standalone and fallback-only roles. If it wins broad
fronts but loses setup-heavy cases, retain it behind candidate 1 rather than
forcing universal dispatch.

### Wave D: repeated-query heuristic

Implement four-landmark prepared A* and measure grouped story queries. Only add
separator-aware landmark selection after farthest-point tables establish that
obstacle-aware lower bounds actually reduce rooms slack enough to pay for their
loads.

### Wave E: topology research

Prototype the articulation-only separator graph with diagnostics before public
API work. Continue only if existing rooms/maze families expose enough block-cut
structure to prune most cells. Otherwise record the negative result and avoid a
wide-portal generalization without evidence.

### Wave F: promotion decision

Choose among:

1. retain `AStar` and publish faster specialists;
2. optimize `AStar` internally with proven generic-safe pieces;
3. recommend an explicit uniform solver such as `HedgedAStar` for
   `StaticUnweightedGrid` while keeping generic weighted-capable `AStar` public;
4. recommend a prepared solver only for a newly distinguished repeated-query
   use case.

Promotion requires updating `src/solver_portfolio.rs`, solver portfolio tests,
README/quickstart surfaces, stability/catalog artifacts, and benchmark reports
in one deliberate packet. Do not rename `AStar` into an adaptive portfolio
silently; users who request a named algorithm should still get that algorithm.

## Most likely winning combination

The best first-principles design from current evidence is:

1. a specialized uniform A* probe using direct-index dense storage and a
   monotone equal-`f`-friendly frontier;
2. a hard expansion budget scaled from Manhattan distance;
3. a clean switch to bidirectional bitwave when the probe exposes heuristic
   misalignment;
4. a separate prepared landmark lane for repeated queries on static maps.

This combination does not ask one heuristic or data structure to solve every
regime. It preserves the repository's strongest result—near path-length work on
aligned maps—caps the known rooms failure, gives broad fronts a hardware-friendly
exact engine, and reserves expensive topology knowledge for workloads that can
amortize it.
