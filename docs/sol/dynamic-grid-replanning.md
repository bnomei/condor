# Dynamic grid replanning: D* Lite and beyond

## Decision summary

The current `DStarLite` is not an independent D* Lite implementation. It is a
product-name wrapper around `LifelongPlanningAStar`, which performs a
start-rooted LPA* search with fixed endpoints. That is a useful baseline, but it
also means the present D* Lite and LPA* benchmark rows measure the same engine.

The next experiments should be run in this order:

| Rank | Candidate | Expected payoff | Risk | Recommendation |
| --- | --- | --- | --- | --- |
| 1 | Exact integer incremental core + certificate fast paths | High on every trace; especially no-op, off-path, no-path, and long paths | Low-medium | Implement first as the new `DStarLite` engine |
| 2 | Damage-adaptive incremental/A* portfolio | High on on-path, corridor-door, tiny, and large-rewrite anti-thesis cases | Low | Layer on candidate 1 behind a deterministic policy |
| 3 | Support-counted dynamic shortest-path DAG | Potentially large reduction in tie-heavy open rooms and corridor repairs | Medium-high | Prototype as a separate solver, not inside the production type initially |
| 4 | Exact dynamic separator graph | Potentially dominant on large maps with repeated local edits | High and memory-sensitive | Build only after a scale-focused corpus exists |
| 5 | Dual-ended repair fronts with meet certificates | Wild card: can localize both increases and newly opened shortcuts | High | Research prototype after candidates 1-3 |

The first shippable contender is a composition, not one isolated trick:

1. replace `f64` costs and lazy duplicate-heavy queue entries with exact
   integer labels and an indexed/generation-aware open set;
2. cache the last exact path and certify updates which cannot invalidate its
   optimality;
3. route repair-hostile batches to restart A* before paying incremental repair
   cost;
4. never cold-restart merely because the correct answer is no path.

This preserves the existing `GridReplanner` contract and exact 4-connected,
destination-cell-cost semantics.

## Repository-grounded baseline

### What exists

- `src/algorithms/d_star_lite.rs` contains only a `LifelongPlanningAStar`
  field and forwards every `GridReplanner` method.
- `src/algorithms/lifelong_planning_astar.rs` stores a cloned `Grid`, `g` and
  `rhs` arrays as `Vec<f64>`, and a lazy `BinaryHeap`.
- Its heuristic and propagation are start-rooted: `rhs(start) = 0`, Manhattan
  distance is measured to the goal, and path reconstruction walks backward
  from goal to start.
- `update_cell` and `update_cost` immediately update the edited vertex and all
  four walkable neighbors. Multiple edits therefore enqueue overlapping work
  repeatedly before `replan`.
- `replan` runs the incremental loop, but if the result is `NoPath` it calls
  `initialize` on a cloned grid. A legitimate disconnected answer therefore
  pays for a second search, discards the repair counters, and throws away the
  converged incremental state.
- `reconstruct_path` allocates a `BTreeSet`, scans neighbors at every step, and
  costs `O(path_length * log(path_length))` beyond the neighbor scans.
- `Grid::neighbors4` allocates a `Vec` in every call. It is used in the hottest
  propagation and reconstruction loops.
- `SearchStats` exposes only `visited_nodes`, so queue pushes, stale pops,
  vertex updates, repair/cold fallback, path reconstruction, and peak memory
  are invisible.

### What the checked-in evidence says

`artifacts/benchmark-reports/replan-story-pack-v0.json` is more informative
than the one-trace starter artifact:

- off-path single-cell blocks correctly need zero repaired vertices, but still
  take roughly 2.7-5.3 microseconds in the checked-in capture;
- on-path open-field repairs visit 182 versus 62 A* nodes at 64 square, and 278
  versus 94 at 96 square;
- corridor-door repairs visit 2,086 versus 1,327 A* nodes and 1,860 versus
  1,278;
- large rewrites visit 384 then 256 nodes while restart A* visits 85;
- tiny repairs visit 84 while restart A* visits 30;
- a diagonal open 48 square cold initialization visits 1,849 nodes while A*
  visits 85, showing the lexicographic LPA* plateau cost on tie-heavy geometry.

The checked-in `d-star-lite-replan-trace-pack-v0-alpha.json` and corresponding
LPA* artifact have almost identical behavior, as expected from the wrapper.
Their old 5x5 cold-start count of 1,457 also conflicts with the much newer
story capture behavior and should be treated as stale performance evidence
until regenerated.

### Correctness gaps the benchmark currently cannot see

1. `f64` cannot distinguish every `usize` cost above `2^53`. The unit test for
   `usize::MAX` proves saturation is returned, but does not prove the chosen
   path is optimal when two huge integer path costs collapse to the same
   floating value.
2. The fixture `replan_trace_pack_v0.toml` has one 5x5 trace and its integration
   test applies only cell updates; cost updates are parsed but not exercised by
   that test loop.
3. The story pack has useful thesis/anti-thesis shapes but only one or two
   update steps per trace and no repeated reopen/reblock oscillation, dense
   cost decrease, long-lived heap, or high-cost precision cases.
4. Wall-clock values come from one-shot `Instant` calls inside an example, not
   a warmed Criterion distribution. They are directional evidence, not a
   stable performance authority.
5. `visited_nodes` counts only vertices that pass stale/consistent checks. It
   does not reveal a candidate which visits fewer vertices but performs many
   more heap operations.

## Non-negotiable correctness contract

All exact candidates below must satisfy the same contract before performance
is considered:

- The grid is finite, rectangular, and 4-connected.
- Blocked cells are impassable.
- Moving from `u` to open neighbor `v` costs `traversal_cost(v)`.
- Costs are positive `usize` values. Path accumulation uses checked or
  explicitly saturating integer arithmetic consistent with `Path` and A*.
- For every initialized valid endpoint pair and every accepted update prefix,
  `replan` must match restart A* on found/no-path and exact saturated cost.
- Returned paths must start/end at the request endpoints and pass
  `Grid::path_is_walkable`; recomputing destination-cell costs must equal the
  reported path cost.
- Multiple equal-cost path shapes are allowed.
- Update order is observable. A batch optimization may coalesce repeated
  writes only to the final grid state before a single `replan`.
- No iteration budget may turn an unknown/incomplete repair into `NoPath`.
  Budget exhaustion must continue with another exact algorithm.
- Candidate-specific cached certificates must be invalidated conservatively.
  Uncertainty means repair or restart, never optimistic reuse.

Use restart `AStar` as the benchmark oracle on normal integer ranges and add a
tiny checked-`u128` Dijkstra oracle in tests for near-`usize::MAX` adversarial
cases. The latter avoids using the same saturation behavior to validate itself.

## Candidate 1: exact integer core with certified fast paths

### Idea

Replace the forwarded LPA* state with a purpose-built exact incremental core,
then avoid entering that core when the cached optimal path itself proves the
answer.

The core can initially remain start-rooted LPA*. A later moving-start API would
justify true reverse D* Lite (`rhs(goal) = 0`, heuristic relative to the moving
start, and `km`), but reversing the search alone does not solve the current
fixed-endpoint plateau or heap problems. Product honesty should be explicit in
module docs until moving-start semantics exist.

Represent costs as:

```text
Cost = Finite(usize) | Infinity
Key  = (saturating_add(min(g, rhs), manhattan), min(g, rhs), stable_index)
```

`stable_index` is only deterministic tie ordering, not part of the convergence
lower bound. Use a generation-aware indexed heap:

- `open_generation[cell]` increments whenever a cell is rescheduled;
- heap entries contain `(key, cell, generation)`;
- stale entries are rejected by generation without recalculating floating
  keys;
- optionally compact/rebuild the heap when physical entries exceed
  `4 * live_inconsistent.max(1)`.

Cache the last exact `Path`, its cost, and a dense `path_position: Vec<u32>`
with an epoch. While recording updates, retain old and new cell/cost values and
coalesce repeated writes per point.

The following `O(number_of_updates)` certificates are exact:

- A batch containing only blocks or cost increases strictly outside the
  cached path leaves the cached path feasible and cannot make any competitor
  cheaper. Return it unchanged.
- A batch containing only cost decreases on cells already in the cached path,
  with no walkability changes and every decreased cell represented on that
  simple path, leaves that path optimal: it receives every available decrease,
  while any competing simple path receives at most the same set of decreases.
- Exact no-op writes can be dropped immediately.

Do not certify unblocks, off-path cost decreases, mixed increase/decrease
batches, or any update which blocks/increases a cached path cell.

### Implementation shape

- Rewrite `src/algorithms/d_star_lite.rs` to own `Grid`, request, exact `g/rhs`
  arrays, open-set state, cached path membership, and a pending-update map.
- Add private reusable structures in
  `src/algorithms/incremental_grid_core.rs` if LPA* should also adopt the exact
  queue; register it in `src/algorithms/mod.rs` without exporting it.
- Keep `GridReplanner` in `src/replanning.rs` source-compatible. An optional
  additive `update_cells`/`update_costs` helper can batch calls, but correctness
  must not depend on callers using it.
- Add a crate-private nonallocating neighbor-index iterator in
  `src/grid/mod.rs`; migrate only the incremental hot loops first.
- Add `DStarLite::inspect_last_replan()` returning a
  `DStarLiteDiagnostics` snapshot, following the existing `AStar::inspect`
  pattern. Do not overload `SearchStats` with algorithm-specific fields.
- Remove the unconditional `NoPath -> initialize` branch. Cold fallback occurs
  only after an explicit incomplete/budget outcome and must report that mode.
- Replace `BTreeSet` reconstruction detection with a dense reconstruction
  epoch and cache a best predecessor whenever `rhs` changes. Verify the cached
  predecessor still realizes `rhs` before following it.

Likely tests:

- extend `tests/dynamic_replanning_v0.rs` with cost updates and path validity;
- add focused internal tests beside `d_star_lite.rs` for queue generations,
  integer-key ordering, no-path convergence, and every certificate boundary;
- extend `tests/public_invalid_input_boundaries_v0.rs` only if public update
  behavior changes;
- add `tests/dynamic_replanning_differential_v0.rs` for deterministic random
  traces against A*.

### Failure regimes and risks

- Exact `usize` labels need a carefully reviewed infinity/addition helper;
  using `usize::MAX` as both a finite saturated value and infinity is invalid.
- Cached predecessor pointers become stale under increases; reconstruction
  must validate the equality, not trust the pointer.
- The cost-decrease certificate is safe only for a simple cached path and when
  all decreased cells are on it. Start-cell cost is not charged by the current
  movement model and must be excluded from delta arithmetic.
- Heap compaction can cost `O(n)` at an unlucky step; measure amortized and p99
  latency separately.

### Instrumentation

Record per replan:

- `mode`: `certificate`, `incremental`, `restart_astar`, or `resumed_repair`;
- updates received, distinct updated cells, no-op updates, and coalesced writes;
- vertices made inconsistent, vertex-update calls, relaxations;
- heap pushes, physical pops, stale pops, consistent pops, rebuilds, peak
  physical heap length, peak live inconsistent count;
- repaired vertices and reconstruction steps;
- certificate kind and rejection reason;
- incremental and fallback nanoseconds separately;
- resident bytes for `g`, `rhs`, heap, generations, parent, and path-membership
  arrays.

### Ablations

Run the same engine with:

1. integer keys only;
2. integer keys + generations;
3. plus heap compaction;
4. plus nonallocating neighbors;
5. plus cached predecessor reconstruction;
6. plus no-op coalescing;
7. plus path certificates.

This prevents a fast certificate workload from hiding a slower repair core.

### Keep/revert thresholds

Keep the engine only if:

- every differential step matches the exact oracle;
- no cold fallback is triggered by a converged no-path result;
- median repair time improves at least 20% over the current wrapper across the
  expanded story corpus, with no family slower by more than 10%;
- certificate-qualified steps are at least 2x faster at p50 and perform zero
  repaired-vertex pops;
- peak heap entries after 10,000 oscillating updates stay below 6 times grid
  cells and do not grow monotonically after warmup;
- cold initialization is no more than 10% slower than current D* Lite and no
  more than 2x restart A* on the weighted geometric mean.

Revert individual ablations which miss those local thresholds even if the
combined candidate wins.

## Candidate 2: damage-adaptive exact portfolio

### Idea

The story artifact already identifies workloads where restart A* dominates:
on-path open rooms, corridor closures, tiny maps, and large rewrites. Predict
those cases before repair rather than discovering them after an expensive
incremental pass.

Compute a deterministic damage score from facts available after batching:

- distinct update count and fraction of grid cells;
- updates intersecting the cached path;
- minimum path position touched and remaining cached suffix length;
- total Manhattan bounding-box area of updates;
- whether updates are blocks/increases versus opens/decreases;
- current heap debt (`physical_entries - live_inconsistent`);
- prior exponentially weighted ratios of incremental pops/time to restart A*
  for this replanner instance.

Start with a transparent fixed rule, not an opaque learned model. Example
initial policy:

```text
restart if cells <= 1024
    or distinct_updates >= max(32, cells / 16)
    or (path_hit && estimated_invalid_suffix >= previous_astar_visited / 2)
    or heap_debt >= cells
otherwise incremental
```

Both branches are exact. A restart returns A*'s result and resets the
incremental core from the new grid only when future reuse is likely. To avoid
doing A* and a full LPA* initialization back-to-back, allow a `RestartOnly`
state which holds the exact A* path and defers incremental state construction.
Certificate-eligible updates can still reuse that path. The first later batch
which selects incremental mode pays the initialization once.

An alternative is a work-budget race: run repair for at most `B` meaningful
vertex pops, preserve its incomplete queue, then run A*. Return A* immediately
and resume/replace the repair state only on a later call. This is exact but has
more state complexity; evaluate it after the pre-decision policy.

### Implementation shape

- Add `DStarLitePolicy` and a builder in `src/algorithms/d_star_lite.rs`:
  `IncrementalOnly`, `AdaptiveExact`, and `RestartOnly` for ablations.
- Keep `DStarLite::new()` deterministic and choose `AdaptiveExact` only after
  benchmark gates pass; until then default to `IncrementalOnly`.
- Store the latest exact A* path and diagnostics in either mode.
- Add policy fields to `DStarLiteDiagnostics` and report them from
  `examples/capture_replan_story_report.rs`.
- Add a `replanning` Criterion group in `benches/baseline.rs`; setup must clone
  a prepared initial solver outside the timed iteration, apply the same batch,
  then time exactly one `replan`.

### Failure regimes and risks

- Rebuilding incremental state immediately after A* erases the portfolio win.
- A rule trained on the current open-field-heavy story pack may misroute maze,
  weighted, or long-lived traces.
- Wall time is noisy at microsecond scale. Policy features must use structural
  counters; timing history can be advisory, never the only trigger.
- Switching modes changes memory residency. Account for both retained and
  discarded state.

### Benchmark and ablations

Compare:

- current D* Lite wrapper;
- candidate 1 incremental-only;
- restart A* every step;
- adaptive fixed rule;
- oracle selector choosing the faster branch after measuring both (an upper
  bound, not a deployable solver);
- work-budget race at `B = 32, 128, 512` meaningful pops.

Ablate every feature from the damage score and sweep thresholds on a training
half of generated traces. Freeze the policy, then report only the held-out
half plus all hand-authored traces.

### Keep/revert thresholds

Keep adaptive routing if it preserves exactness and:

- is within 15% of `min(candidate-1, restart-A*)` on at least 90% of held-out
  steps;
- improves weighted geometric-mean repair time by at least 25% over candidate
  1 alone;
- has no p99 regression above 25% against the faster fixed strategy in any
  named family;
- chooses restart on at least 75% of current tiny and large-rewrite steps, and
  incremental/certificate on at least 90% of off-path local steps.

If the adaptive rule fails, retain explicit user-selectable policies; the
exact engines remain useful without automatic routing.

## Candidate 3: support-counted dynamic shortest-path DAG

### Idea

LPA* stores scalar consistency at every cell but does not explicitly represent
how many equal-cost predecessors support that value. In tie-heavy grids, one
blocked cell can cause broad underconsistent propagation even though most
downstream distances have another equally optimal parent.

Build a start-rooted shortest-path DAG:

- `distance[v]` is the exact shortest saturated cost;
- `support_count[v]` counts predecessors `u` satisfying
  `distance[u] + cost(v) == distance[v]`;
- one canonical parent is retained for reconstruction;
- reverse child links identify vertices for which an edited vertex was an
  optimal predecessor.

For an increase/block, remove invalid supports. A vertex is invalidated only
when its support count becomes zero; then propagate to its supported children.
Seed invalidated vertices from unaffected boundary predecessors and run an
integer priority repair. For a decrease/open, seed the edited vertex with its
best predecessor and propagate only strict improvements or new equal-cost
supports. Stop once the goal distance and its dependency cone are certified.

This is a different dynamic algorithm, not an LPA* queue tweak. It should be
especially strong when open rooms contain many equal shortest paths.

### Correctness/optimality argument to prove

The invariant is that every finite `distance[v]` has at least one realizable
optimal predecessor chain to start, and every edge capable of lowering a
distance is eventually relaxed. Increase repair first removes every chain
using changed edges, then Dijkstra-like boundary propagation computes the
minimum replacement. Decrease repair is ordinary monotone relaxation.
Positive cell costs prevent useful cycles.

Do not ship based on the intuition alone. Add a design proof covering batched
mixed increases/decreases; the safe first implementation may process the batch
as all invalidations followed by all improvements against the final grid.

### Implementation shape

- New `src/algorithms/support_dag_replanner.rs` implementing `GridReplanner`.
- Dense arrays for distance, support count, canonical parent, and intrusive or
  compact child adjacency. Avoid `Vec<Vec<_>>`; the grid degree is four, so
  fixed `[Option<usize>; 4]` support masks or bitmasks are sufficient.
- Export experimentally from `src/algorithms/mod.rs` and `src/lib.rs` only
  after differential tests pass; before that keep it crate-private and drive
  it from internal tests/bench helpers.
- Reuse pending-update coalescing, exact `Cost`, nonallocating neighbors, and
  diagnostics from candidate 1 via private modules.

### Failure regimes and risks

- Equal-cost support bookkeeping is easy to corrupt under simultaneous cell
  cost and walkability edits.
- A large increase near the start can invalidate most of the grid, making a
  restart cheaper.
- Maintaining reverse supports adds writes and memory even for workloads where
  LPA* repairs zero vertices.
- Saturated distances require special equality semantics: two overflowed
  values must not manufacture a false optimal support.

### Instrumentation, ablations, and thresholds

Add `supports_added`, `supports_removed`, `zero_support_invalidations`,
`invalidated_vertices`, `boundary_seeds`, `distance_decreases`, and
`distance_increases`.

Ablate support counts against a single-parent invalidation tree, and compare
full-grid DAG construction versus goal-bounded construction. Measure support
maintenance time separately from repair queue time.

Keep for a production follow-up only if exact differential tests pass and it:

- reduces repaired vertices by at least 40% on open on-path and corridor-door
  families relative to candidate 1;
- improves their time by at least 20%, not just counters;
- uses no more than 1.75x candidate-1 resident memory;
- regresses off-path certificate steps by no more than 5% and cold starts by no
  more than 20%.

Otherwise keep the experiment as evidence that equal-path support maintenance
cost exceeds its avoided invalidation.

## Candidate 4: exact dynamic separator graph

### Idea

Partition the grid into square tiles. For each tile, treat every open boundary
cell as a portal and maintain exact shortest distances between its portals
using only cells inside that tile. Adjacent portal cells across tile borders
are connected with the normal destination-cell edge cost. Any grid path can be
decomposed at tile crossings, so a graph containing all boundary cells and
exact intra-tile distances is lossless, unlike a sparse HPA* abstraction.

For a request, connect start and goal to the portals of their tiles with exact
local searches, then search the separator graph and unpack its local witness
paths. An update rebuilds only touched tiles (and border adjacency). Cache the
abstract shortest-path state incrementally across repairs.

This trades area-wide dynamic propagation for local tile rebuilding plus a
much smaller graph search. It is a serious candidate for 256 square and larger
maps with spatially local edits, not for the current tiny corpus.

### Implementation shape

- New `src/algorithms/dynamic_separator_replanner.rs`.
- Reuse or generalize prepared-grid concepts from `src/preprocessed_grid.rs`
  and hierarchical structures from `src/hierarchical.rs`, but do not inherit
  approximate portal pruning.
- `TileCache` stores boundary IDs, exact distance matrix, and compressed local
  predecessor witnesses. Start with tile widths 8, 16, and 32.
- Dirty tiles rebuild once per batch. A border edit dirties both adjacent
  tiles.
- The top-level graph may use candidate 1's exact incremental core over portal
  nodes, or restart A* when few portals exist.

### Correctness/optimality contract

Every legal crossing cell must be represented; each intra-tile macro edge
must equal an exact constrained shortest path and retain a valid witness.
Concatenated witnesses must reproduce the macro cost under destination-cell
charging. No portal sparsification is allowed in the exact variant.

### Failure regimes and risks

- A tile with perimeter `O(b)` has `O(b^2)` portal pairs; storage across the
  grid is `O(grid_cells * b)` before compression.
- Rebuilding all-pairs local distances can dominate single-cell updates,
  especially in open tiles.
- Paths that weave across a border repeatedly enlarge the abstract search.
- Small maps and broad rewrites should route to A*.

### Benchmark, ablations, and thresholds

Add 256, 512, and 1024 square generated traces with obstacle densities 0%,
10%, 30%, and room/corridor structure. Sweep tile size; compare full matrices
with on-demand portal-pair caching and compressed predecessor trees. Include
single-tile, border-straddling, and 5x5 tile-cluster updates.

Keep only if, at 512 square and above:

- exactness holds for every prefix;
- median local-repair time is at least 2x faster than candidate 2;
- p99 is at least 1.25x faster for updates touching at most four tiles;
- total prepared memory stays below 8 bytes per grid cell per chosen tile
  width beyond the base grid, or a separately accepted documented budget;
- preparation amortizes within 100 replans on the target corpus.

## Candidate 5: dual-ended repair fronts with meet certificates

### Idea

Maintain two exact dynamic distance fields: one from start and one from goal.
The current optimal cost is the minimum over adjacent meeting states of
`d_start[u] + edge(u,v) + d_goal[v]`. Updates create dirty cones in both
fields. Repair the side with the smaller estimated cone first and use the
other side as an exact upper/lower certificate; alternate fronts until their
minimum unsettled keys cannot improve the best meet.

Unlike ordinary bidirectional A*, both fronts persist across updates. Unlike a
single LPA* field, newly opened shortcuts near either endpoint can be absorbed
from the nearer side. A sparse set of meeting witnesses can also support fast
reconstruction.

### Implementation shape

- Prototype in `src/algorithms/dual_repair.rs` using two instances of a private
  exact dynamic-distance core.
- Store forward cost as cost-to-enter and reverse transitions carefully: the
  reverse relaxation from `v` to predecessor `u` must charge `cost(v)`, not
  `cost(u)`.
- Maintain a heap of candidate cross-front meets with generations.
- Initially support only fixed endpoints and batches; combine with candidate
  2's restart routing.

### Risks and proof burden

Termination requires a rigorous lower-bound proof when one or both fields are
temporarily inconsistent. Two fields roughly double label memory and update
bookkeeping. In open maps, both fronts may reproduce the same large plateau.
Meet-entry staleness can become worse than the current single lazy heap.

### Benchmark and threshold

Measure directional update distance: edits near start, near goal, centered,
and distributed. Ablate one persistent side, alternating policy, and meet-heap
maintenance. Continue only if it beats candidate 2 by 30% on both near-start
and near-goal update families, stays within 15% on centered edits, and uses
less than 2.25x memory. Otherwise reject the added proof and state complexity.

## Benchmark program

### Competitors

Every report should include:

1. current `DStarLite` wrapper frozen as `legacy-lpa-wrapper`;
2. current `LifelongPlanningAStar` to expose accidental shared behavior;
3. restart `AStar` per update;
4. candidate 1 incremental-only;
5. candidate 1 with certificates;
6. candidate 2 adaptive portfolio;
7. each experimental solver under test;
8. oracle selector (`min` measured time of exact fixed strategies), labeled as
   unattainable hindsight.

Do not compare D* Lite to LPA* as though they were independent until their
implementations diverge.

### Corpus expansion

Keep `fixtures/replan_trace_pack_v0.toml` as a tiny correctness pack. Add a new
versioned benchmark pack rather than turning it into a large performance file.
The expanded pack should contain deterministic seeds and at least these axes:

- scale: 16, 32, 64, 128, 256, 512, optional 1024;
- topology: open, rooms, warehouse aisles, narrow corridors, islands, maze;
- weights: uniform, low-range 1-9, sparse high weights, near-overflow toys;
- update locality: off-path, on-path, near-start, near-goal, bounding boxes,
  scattered;
- operation: block, unblock, cost increase, cost decrease, mixed final-state
  batch, exact no-op;
- batch size: 1, 4, 16, 1%, 10%, 25% of cells;
- duration: 1, 10, 100, 10,000 updates;
- dynamics: monotone degradation, monotone improvement, oscillation, moving
  wall/door, random walk of an obstacle, disconnect/reconnect;
- path effect: unchanged optimum, equal-cost alternate, small detour, global
  reroute, no path.

Each family needs thesis, anti-thesis, and crossover cases. Split generated
seeds into policy-training and held-out sets in the manifest.

### Correctness gates

For every update prefix:

- apply identical final writes to an external oracle grid and the replanner;
- compare found/no-path and exact cost with restart A* or checked-`u128`
  Dijkstra;
- validate endpoints, every cardinal step, walkability, and recomputed cost;
- periodically initialize a fresh instance of the same candidate and compare
  it with the long-lived instance;
- run metamorphic pairs: reflect horizontally/vertically, rotate square maps,
  add a constant to all charged costs where overflow is impossible, and split
  versus coalesce the same final update batch;
- use deterministic property tests to shrink failures into committed fixtures.

Run Miri or sanitizer-oriented tests only where supported, but always run the
project-required `cargo fmt --all` and
`cargo clippy --all-targets --all-features -- -D warnings` for implementation
patches.

### Timing protocol

Add a Criterion `replanning` pack filter to `benches/baseline.rs`.

Measure these separately:

- cold construction/initialization;
- update ingestion without replan;
- one repair after a prepared update batch;
- path reconstruction;
- end-to-end update plus replan;
- a full long-lived trace including heap/cache aging.

For repair microbenchmarks, construct and initialize outside the timed closure,
clone the prepared solver state per iteration if cloning is representative, or
use `iter_batched` with setup excluded. Never time fixture parsing or JSON.
Report median, MAD, p95/p99 where the harness supports it, throughput in
updates/second, and weighted geometric means by family. Pin the same build
profile and record CPU/toolchain metadata.

### Primary metrics

- end-to-end nanoseconds per replan and per trace;
- exact-cost mismatch count and invalid-path count (both must be zero);
- meaningful repaired vertices;
- relaxations and vertex-update calls;
- heap pushes, pops, stale fraction, compactions, peak entries;
- update ingestion time and distinct/coalesced update counts;
- reconstruction time and path length;
- cold-fallback count and reason;
- bytes allocated, allocation count if available, and peak resident solver
  bytes;
- crossover point against restart A* by grid size, update batch size, and path
  damage.

Visited nodes remains useful but cannot be the sole work metric.

## Recommended implementation sequence

1. **Evidence repair.** Regenerate both starter artifacts, add diagnostics to
   capture, and add Criterion replanning groups. This establishes whether the
   old 1,457-visit 5x5 row is stale.
2. **Correctness hardening.** Add differential/property traces, cost-update
   coverage, repeated no-path/reconnect, and near-overflow oracle cases.
3. **Candidate 1 core.** Land exact costs, generation heap, no-path state
   preservation, nonallocating neighbors, and reconstruction changes as
   individually benchmarked commits.
4. **Certificates.** Add no-op and cached-path certificates with explicit
   diagnostics and adversarial tests.
5. **Candidate 2.** Add fixed policies, generate held-out crossover corpus,
   then freeze an adaptive threshold profile.
6. **Candidate 3 prototype.** Judge support DAG behavior on tie-heavy and
   corridor families. Promote only after a proof note and differential soak.
7. **Scale decision.** If real target maps are 256 square or larger with many
   local edits, fund candidate 4. Otherwise stop; its preparation complexity is
   not justified by the current corpus.
8. **Research wild card.** Prototype candidate 5 only after the diagnostics
   can show update distance from each endpoint and actual repair cones.

The crucial stop rule is feature-complete evidence, not novelty: a candidate
that wins only `visited_nodes`, only off-path no-ops, or only hand-selected
traces does not replace the current solver. The production choice must remain
exact, bound memory over long traces, beat or route around restart A* in its
anti-thesis regimes, and expose enough diagnostics to explain every fallback.
