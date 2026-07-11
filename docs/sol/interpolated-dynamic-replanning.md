# Interpolated dynamic replanning: FieldDStar and beyond

## Decision summary

The current `FieldDStar` is a useful API and fixture baseline, but it is not an
incremental algorithm and it does not implement a Field D* interpolation
recurrence. Every `replan` constructs all walkable cell-center candidates and
runs a fresh array-scanned Dijkstra search over an implicit, unusually
restricted graph. The checked-in capture artifacts prove agreement with a few
tiny witnesses; they contain no timings, queue work, update locality, memory, or
comparison against a restart solver.

The most promising experiments are:

| Rank | Candidate | Contract | Expected payoff | Recommendation |
| --- | --- | --- | --- | --- |
| 1 | Incremental edge-interpolation repair | Exact fixed point of a specified Field-D local interpolation stencil; not global continuous optimality | Real local repair, much better scaling, honest `FieldDStar` semantics | Implement first |
| 2 | Certified adaptive boundary intervals | Feasible upper bound plus rigorous lower bound; converges to an explicit additive or multiplicative tolerance | Strongest path-quality story under the repository cost integral | Build as the quality oracle and a bounded production contender |
| 3 | Exact incremental center graph | Exact for the current candidate graph and therefore migration-safe, but not globally continuous-optimal | Low-risk speedup and differential oracle for candidate 1 | Implement in parallel with the corpus |
| 4 | Damage-adaptive exact/stencil portfolio | Preserves the selected component solver's declared contract | Avoids incremental overhead on global rewrites and tiny maps | Add after candidates 1 and 3 are measured |
| 5 | Dynamic portal and separator hierarchy | Exact for its portal graph, or certified when backed by candidate 2 intervals | Potentially dominant on large repeated-update maps | Prototype after scale traces exist |
| 6 | Bidirectional refracting wavefront | Certified interval result if all discarded wavefront pieces retain lower bounds | Wild high-upside approach for weighted long-range queries | Research branch only |

The first shippable improvement should combine candidate 1 with candidate 3 as
a safety implementation: use the interpolation engine when its stencil and
numeric invariants are supported, retain a fast exact implementation of the
current center-graph semantics as a differential baseline, and label both
contracts. Candidate 2 should decide whether the interpolation quality is good
enough; fixture witnesses must not be treated as a global-optimality oracle.

## Repository-grounded baseline

### What `FieldDStar` actually does

`src/algorithms/field_d_star.rs` stores only a cloned `Grid`, the request, and
the fixed `CellLengthWeightedV0` cost-model tag. `update_cell`, `update_cost`,
and `update_goal` mutate those fields. They preserve no labels, open set,
dependency graph, previous path, or repair frontier.

`solve` first runs `query_interpolated_grid`, which maps each fractional
endpoint to its containing cell and performs a full 4-connected reachability
probe. A connected request then enters `shortest_interpolated_path`, which:

1. creates nodes `[start, goal, every walkable cell center]`;
2. uses an array scan to select the minimum unvisited label;
3. considers every other node as a possible neighbor;
4. permits only the direct start-goal edge, axis-aligned node pairs, and an
   endpoint-to-the-center-of-its-own-cell edge;
5. validates each allowed edge by integrating its segment over crossed cells;
6. reconstructs the shortest path in that finite graph.

For `N` candidates, minimum selection and neighbor scanning are `O(N^2)`.
`interpolated_segment_cost` currently scans every vertical and horizontal grid
boundary to find crossings, so a dense worst case also carries an
`O(width + height)` factor per tested segment. The implementation allocates
fresh nodes, distances, parents, and visited vectors on every step.

This graph admits a direct diagonal from start to goal, but ordinary
cell-center-to-cell-center motion is axis-aligned. A detour is therefore
Manhattan-shaped except for the two endpoint anchor edges. That is neither a
normal any-angle visibility graph nor the local edge-interpolation model
usually implied by the public type name.

### The cost and geometry contract that exists

`CellLengthWeightedV0` integrates Euclidean segment length times the positive
integer traversal cost of the cell containing each open segment interval.
`interpolated_segment_cost` splits at grid boundaries and samples each open
interval midpoint. Points on a grid boundary belong to the cell selected by
`floor`; a segment lying exactly on a boundary consequently charges one
particular side. Zero-length segments cost zero.

Before search, `query_interpolated_grid` requires the endpoint cells to belong
to the same 4-connected walkable-cell component. This rejects connectivity
that exists only through diagonal point contact. Any replacement must preserve
that topological rule unless a versioned cost/geometry model deliberately
changes it.

There are at least three distinct notions of optimality which must not be
conflated:

- **Center-graph exactness:** minimum cost among the finite candidates and
  edges described above. The current search intends this contract.
- **Stencil exactness:** the converged solution of a declared local
  edge-interpolation recurrence. This is the honest contract for candidate 1.
- **Continuous-region optimality:** infimum over every legal continuous path
  through the piecewise-constant weighted cell regions. Bends may occur at
  arbitrary boundary points; neither center-graph nor stencil exactness proves
  this contract.

### Partial and fallback semantics are separate

When 4-connected reachability is lost, `best_partial_interpolated_path` runs an
unweighted BFS from the start cell. It selects the reachable cell center with
lexicographic objective:

1. least Euclidean distance from center to requested goal;
2. fewest 4-connected BFS steps;
3. lowest row, then lowest column.

It reconstructs the BFS-parent center path, not a minimum
`CellLengthWeightedV0` path to that selected target. A one-point partial path is
reclassified as `Fallback`. Candidate comparisons must preserve this exact
policy initially or version it explicitly; changing partial target quality in
the same patch as the full-path engine makes fixture and product differences
impossible to attribute.

### What the current evidence proves and does not prove

The four interpolated fixture packs contain only 11 traces and 18 total steps.
Most maps are one-dimensional rows or at most 3x3. They cover one diagonal
block, one weighted center increase, one complete wall, endpoint invalidation,
moving goals, one-cell partial paths, and start-only fallback.

The `field_d_star_*` tests generally compare exact witness point counts and
costs at `1e-9`. Useful as API regression checks, these tests do not contain an
independent optimum. The fixed-goal test even permits an expected `NoPath` step
to return `Fallback`, which weakens outcome parity.

The four checked-in FieldDStar JSON reports repeat expected cost, derived cost,
and witness count. `captured_at_epoch_seconds` is the only runtime-related
field. The capture example never measures elapsed time and does not serialize
`visited_nodes`; the Criterion `baseline` bench has no interpolated-replanning
pack at all. The “capture-only” scorecard label is therefore literal, not a
performance benchmark.

## Non-negotiable contracts and numeric policy

Before optimizing, add a versioned `InterpolatedGeometryContract` description
to documentation and captures. For the existing version it must state:

- finite endpoints in `[0,width) x [0,height)`;
- endpoints must lie in walkable cells;
- topology is 4-connected by cells; diagonal point contact is not passage;
- blocked-cell interiors are impassable;
- boundary ownership follows the existing `floor` convention;
- segment cost is the exact sum, within reviewed floating rounding, of length
  inside each owned cell times that cell's positive traversal cost;
- updates take effect in call order, with the final state observed by `replan`;
- `Found` paths start and end at the current request points and independently
  pass `InterpolatedPath::from_points_on_grid`;
- invalid start, invalid goal, partial, fallback, and no-path remain distinct;
- an incomplete search may never be returned as `NoPath` or as an uncertified
  `Found` result.

Use `f64::total_cmp` and stable integer tie fields for all queues. Do not use a
single global `1e-9` to decide both geometric identity and label consistency.
Define scale-aware tolerances:

```text
geom_tol = 32 * EPSILON * max(width, height, 1)
cost_tol(a,b) = 64 * EPSILON * max(abs(a), abs(b), 1)
```

These are equality/tie policies, not permission to terminate a bounded solver.
A certified candidate must separately report its proven lower and upper bounds.
All sums should use compensated accumulation or a deterministic pairwise sum.
Every queue key and path cost must reject NaN and infinity unless infinity is a
deliberate internal unreachable sentinel.

For each result, expose a quality label similar to:

```text
InterpolatedQuality::CenterGraphExact
InterpolatedQuality::StencilExact { stencil_version }
InterpolatedQuality::Certified { lower_bound, upper_bound }
InterpolatedQuality::FallbackPolicy
```

This can begin in diagnostics/captures before widening the public result type.

## Candidate 1: incremental edge-interpolation repair

### Idea

Implement the algorithm the type name promises: retain `g`/`rhs` values and an
inconsistency queue across updates, but define each local right-hand-side value
by minimizing through a continuous point on a neighboring grid edge rather
than selecting only a neighboring center.

Use grid corners or a dual vertex lattice as states. For a state `s`, each
admissible local stencil chooses an adjacent edge with endpoints `a,b` and a
parameter `t in [0,1]`. Its candidate is:

```text
local_cost(s, lerp(a,b,t)) + (1-t) * g(a) + t * g(b)
```

`local_cost` follows the selected triangular/cell ownership convention. For a
constant local density the one-dimensional minimization has an analytic
stationary point plus endpoint candidates. Clamp the stationary point, evaluate
all candidates with stable arithmetic, and retain `(edge,t)` as the
predecessor. Weighted transitions must specify which cell density applies; do
not average adjacent cells implicitly.

The core is a dynamic shortest-hyperpath problem. `rhs(s)` is the minimum over
its incident interpolation stencils. When a cell changes, invalidate the
stencils whose local cost or legality touches that cell, update their dependent
vertices, and propagate inconsistency exactly as in LPA*/D* Lite. A moving goal
can either re-root the reverse field at the new goal or, initially, rebuild
goal-adjacent initialization while retaining unaffected map preprocessing.

### Precise correctness claim

Candidate 1 is exact for the unique least fixed point of
`FieldStencilV1` under the documented edge interpolation, topology, and tie
rules, up to the stated floating evaluation policy. It is not claimed to find
the globally shortest continuous path under `CellLengthWeightedV0`.

The implementation must prove operational equivalence to a cold label-setting
solver for the same recurrence after every update prefix. A high-resolution
continuous oracle may show the stencil's approximation error, but that error is
not an implementation failure unless it exceeds the candidate's separate
quality gate.

Path extraction follows stored `(edge,t)` choices. Because interpolated points
can recursively refer to edge endpoint values, extraction needs either a
monotone decreasing-value proof or a cycle guard plus conservative cold
recompute. The returned polyline must be independently re-integrated under
`CellLengthWeightedV0`; recurrence labels alone are not a path validator.

### Repository implementation shape

- Replace the internals of `src/algorithms/field_d_star.rs`, preserving
  `InterpolatedGridReplanner` and `InterpolatedMovingGoalReplanner`.
- Add crate-private `src/algorithms/field_stencil.rs` for stencil enumeration,
  analytic minimization, dependency indexing, and cold reference solve.
- Add `src/algorithms/interpolated_incremental_core.rs` for dense `g/rhs`,
  generations, open heap, dirty stencil epochs, and diagnostics.
- Register private modules in `src/algorithms/mod.rs`; keep the public export in
  `src/lib.rs` unchanged during the experiment.
- Add a constructor or builder selecting `FieldStencilV1` while `new()` retains
  the accepted default.
- Keep the old center-graph engine under a crate-private candidate name until
  candidate 3 replaces it.
- Extend `InterpolatedSearchStats` only if a cross-solver counter has one
  meaning. Put stencil-specific counters behind
  `FieldDStar::inspect_last_replan()`.
- Refactor boundary splitting from `src/replanning.rs` into a reusable internal
  segment walker that visits only crossed cells, not every grid boundary.

### Incremental details

Store compact reverse dependencies from each cell to affected stencil IDs.
Coalesce repeated writes between replans by cell while retaining old and final
values. Walkability changes invalidate legality; cost changes invalidate local
weights. Queue entries contain `(key1,key2,state,generation,stable_index)` and
stale generations are discarded without floating equality guesses.

For fixed start and goal, choose one orientation and document it. A
goal-rooted value field is attractive because moving the agent start later can
reuse it, but the present API moves the goal, so a start-rooted field may reuse
more state for today's workload. Benchmark both orientations as an ablation;
do not call a start-rooted engine D* Lite merely because it has `g/rhs`.

### Risks and failure regimes

- Interpolation stencils can be monotone but inconsistent under careless
  floating comparisons, causing queue churn or extraction cycles.
- Boundary ownership and blocked-corner legality are much harder at lattice
  vertices than at cell centers.
- A goal move can invalidate the entire heuristic/key order and erase repair
  benefit.
- Dense alternating cost updates may touch most stencils.
- Local interpolation can visibly under-resolve sharp weighted refraction even
  while perfectly satisfying its recurrence.
- Analytic minimization formulas need stable branches near equal endpoint
  labels, zero projected distance, and a stationary point just outside an edge.

### Instrumentation

Record per initialize/replan:

- mode: cold stencil, incremental repair, certified no-op, or cold fallback;
- received/distinct/coalesced/no-op cell and cost updates;
- stencils invalidated and evaluated; analytic interior versus endpoint minima;
- vertices made inconsistent, queue pushes/pops/stale pops/rekeys, peak heap;
- overconsistent and underconsistent expansions;
- goal moves and percentage of labels invalidated;
- extraction steps, fractional edge crossings, cycle-guard trips;
- independent path cost, terminal lower key, and recurrence residual;
- bytes for labels, rhs, predecessors, reverse dependencies, heap, and grid.

### Ablations

1. Cold stencil solver versus current center graph.
2. Incremental state with every update followed by repair versus cold stencil.
3. Analytic edge minimum versus fixed 16/64 sample debug implementations.
4. Start-rooted versus goal-rooted orientation.
5. Immediate update propagation versus dirty-cell batching.
6. Lazy duplicate heap versus generations versus indexed heap.
7. Full reverse dependencies versus local recomputation from edited cells.
8. Direct visible-segment certificate disabled/enabled.
9. Compensated versus ordinary accumulation.

### Keep/revert thresholds

Keep as the `FieldDStar` engine only if:

- zero outcome, cost, or path-validity differences against the cold recurrence
  oracle over every deterministic and randomized update prefix;
- maximum recurrence residual is at most `8 * cost_tol(g,rhs)`;
- no extraction cycle occurs in 10 million generated query/update steps;
- median local-edit repair is at least 2x faster and p95 at least 1.5x faster
  than cold stencil solve on maps of 128x128 or larger;
- cold initialization is no more than 20% slower than candidate 3 on the
  center-graph-comparable corpus;
- median certified-oracle cost ratio is at most 1.01, p99 at most 1.03, and no
  accepted scenario exceeds 1.05; otherwise retain it as a fast approximate
  stencil surface with explicit quality labeling;
- retained memory stays below 96 bytes per cell and peak heap entries below
  six times the lattice-state count after 10,000 oscillating updates.

## Candidate 2: certified adaptive boundary-interval search

### Idea

Treat each open cell boundary as a continuous interval and solve the weighted
region problem by branch and bound. A state carries a boundary interval,
incoming region, and an interval enclosure of achievable cost. Propagation
through a cell maps an incoming interval to outgoing boundary intervals. A
feasible representative ray supplies an upper bound; geometric distance times
the minimum unavoidable density plus predecessor lower bounds supplies a lower
bound.

Split the interval with the largest contribution to the global uncertainty.
Maintain:

```text
U = cost of best independently validated complete path
L = minimum lower bound over every live or deliberately pruned state
```

Terminate only when `U - L <= abs_tol` or, for positive `L`, `U/L <= ratio`.
If a work budget expires first, return `BudgetExhausted { incumbent, L }`, not a
normal `Found` or `NoPath`.

This is deliberately different from claiming symbolic exactness. Arbitrary
weighted boundary crossings can generate algebraic paths whose closed forms
are not practical. Interval enclosures and directed rounding can still provide
a rigorous, useful certificate.

### Correctness contract

The incumbent is always a legal path under `CellLengthWeightedV0`, so `U` is an
upper bound on the global continuous optimum. `L` is a lower bound only if:

- every legal path is represented by some live or summarized interval state;
- interval propagation encloses every boundary crossing and cost;
- dominance pruning retains the minimum lower bound of the pruned family;
- floating interval operations round outward;
- topology and boundary ownership match the public geometry contract.

Then the reported additive and multiplicative gaps are certificates. A finite
upper bound with no valid lower-bound accounting is merely a heuristic and may
not use `Certified` in its result or benchmark label.

### Implementation shape

- Add `src/algorithms/certified_interpolated.rs` as a separate public or
  experimental solver; do not hide budget exhaustion inside `FieldDStar`.
- Add `src/interpolated_geometry.rs` for exact cell-crossing topology,
  outward-rounded interval helpers, and independent path validation.
- Add a bounded outcome in `src/replanning.rs`, separate from the existing
  always-complete trait if necessary.
- Reuse the fixture loaders but add requested tolerance, achieved bounds, and
  termination reason to captures.
- For dynamic repair, index wavefront intervals by cells touched by their
  propagation certificates. An edit invalidates those intervals and their
  descendants; unaffected lower bounds and feasible incumbents remain only
  after revalidation.

Start with a cold solver on maps no larger than 32x32. Its first product role is
the quality oracle for candidates 1 and 3. Add incremental invalidation only
after cold certificates survive exhaustive testing.

### Risks and failure regimes

- Interval dependency explosion in checkerboards, alternating costs, or long
  shallow-angle refraction paths.
- Loose lower bounds can prove very little despite quickly finding a good path.
- Exact corner grazing and boundary ownership can multiply interval cases.
- Outward rounding has a measurable cost and needs platform-repeatability
  tests.
- Dynamic cost decreases invalidate lower bounds more broadly than increases.
- A ratio certificate is meaningless when `L` is zero; use additive bounds.

### Instrumentation and ablations

Record intervals generated/split/dominated/invalidated, maximum depth, live and
peak intervals, outward-round operations, incumbent improvements, lower-bound
progress, gap versus time, dependency fanout, and validated-path failures.

Ablate:

1. Euclidean minimum-density lower bound.
2. Plus component/cut lower bounds.
3. Uniform bisection versus largest-gap split.
4. Scalar representatives versus Snell-stationary representatives.
5. No dominance versus same-boundary interval dominance.
6. Cold rebuild versus dependency invalidation after edits.
7. `f64` outward intervals versus a slower high-precision test backend.

### Keep/revert thresholds

Keep as an oracle if it certifies `U/L <= 1.0001` (or additive `1e-8` when
needed) for every map up to 16x16 in the correctness corpus within 10 seconds
and 512 MiB per query. Keep as a production bounded solver only if it certifies
1.01 on at least 99% of the 64x64 quality corpus within 10x candidate 1's p50,
never understates a high-precision reference gap, and returns explicit budget
exhaustion for the remainder. Incremental repair must reduce median interval
regeneration by 60% and p95 latency by 30% over cold candidate 2; otherwise
retain only the cold oracle.

## Candidate 3: exact incremental current-semantics graph

### Idea

Freeze the current finite graph as `CenterGraphV0`, implement its edges
explicitly and efficiently, then maintain exact shortest-path labels across
updates. This is the safest way to gain real incrementality without silently
changing shipped path shapes or costs.

The graph contract is:

- vertices are current start, current goal, and centers of all walkable cells;
- direct start-goal is an edge when its segment is legal;
- centers on a shared x or y coordinate have an edge when the segment is legal;
- each endpoint connects to the center of its containing cell;
- edge weight is `CellLengthWeightedV0` segment cost;
- no other edge exists.

Under this definition a heap-based cold Dijkstra is exact. Dynamic repair can
use LPA* over the graph, with an admissible lower bound equal to Euclidean
distance times the minimum open-cell traversal cost. A cell edit affects its
center vertex and every horizontal/vertical visibility run crossing that cell;
a weighted edit affects the costs of every graph edge whose segment crosses
the cell.

### Efficient implementation

Build row and column open-run indexes. Within a run, center-to-center segment
costs can be answered by prefix sums of traversal costs; no per-edge boundary
vector is needed. Blocking or opening a cell splits/joins one row run and one
column run. Cost updates change two prefix structures or a Fenwick tree.

Do not materialize all `O(N^2)` collinear edges. Generate relaxations along a
run with a one-dimensional dominance scan, or begin with explicit neighbors on
small maps and establish correctness before compressing. Endpoint direct LOS
uses a grid traversal proportional to crossed cells.

### Repository shape

- Move current semantics into private `src/algorithms/interpolated_center_graph.rs`.
- Add a debug `CenterGraphCold` and `CenterGraphIncremental` sharing edge code.
- Let `FieldDStar` select it only as a compatibility/fallback mode.
- Add center-graph identity to capture artifacts; never label its cost
  `continuous-optimal`.
- Reuse `GridReplanner` lifecycle concepts but do not reuse the integer LPA*
  code without abstracting edge updates and floating keys explicitly.

### Risks

- A single cost edit can affect `O(width + height)` implicit edges and a direct
  endpoint edge.
- Goal moves replace an endpoint vertex and its visibility relationships.
- Prefix structures help weight queries but not blocked-run topology alone.
- Compressing all-pairs collinear relaxation incorrectly can change the graph
  optimum; keep cold explicit differential tests.
- This candidate can become fast while retaining visibly poor paths relative
  to candidate 2.

### Instrumentation and ablations

Record run splits/joins, implicit edges evaluated, prefix queries, graph labels
repaired, heap operations, affected-edge estimates, direct LOS work, and cost
ratio to candidate 2.

Ablate array-scanned versus binary-heap cold Dijkstra, explicit versus run
relaxation, full prefix rebuild versus Fenwick updates, incremental repair
versus cold restart, and Euclidean heuristic disabled/enabled.

Keep if it has exact path-cost parity with the frozen current implementation on
all existing and generated `CenterGraphV0` cases, improves 128x128 cold p50 by
at least 5x, improves local-update p50 by 10x and p95 by 4x, and uses at most 48
bytes per cell excluding the grid. Revert compressed run relaxation if it does
not add a further 20% or produces any differential mismatch.

## Candidate 4: damage-adaptive contract-preserving portfolio

### Idea

Incremental repair is not always cheaper. Select among no-op certificate,
incremental repair, and cold restart using only information known before doing
the expensive work. Candidate 1 and candidate 3 each get their own portfolio;
the dispatcher never substitutes one optimality contract for another.

Useful features are map size, number and bounding box of dirty cells, whether
updates increase or decrease cost, estimated dependency fanout, last-path
intersection, last repair work, goal displacement, heap/live inconsistency
ratio, and time since cold rebuild.

Exact certificates include:

- repeated writes with no final grid change: reuse the prior result;
- only cost increases or blocks outside a validated incumbent path do not make
  that path infeasible or cheaper competitors better, so the prior exact path
  remains optimal for the same solver contract;
- for a previously certified `NoPath`, further blocks/cost increases preserve
  no-path topology, though they do not preserve a partial-path policy result;
- moving the goal invalidates path reuse unless start equals the new goal or an
  independently validated cached field proves the new result.

Use a deterministic threshold profile trained on one half of the traces and
frozen before held-out evaluation. Also report a clairvoyant lower envelope to
show policy regret.

Keep if it recovers at least 70% of the held-out gap between always-incremental
and the clairvoyant per-step choice, improves held-out geometric-mean latency by
15%, and regresses no family by more than 8%. A wrong certificate is a
correctness failure, not a policy miss.

## Candidate 5: dynamic portal and separator hierarchy

### Idea

Represent long unchanged regions by portals on row/column run boundaries or by
small separators between rectangular clusters. Maintain intra-cluster transfer
functions from incoming boundary intervals to outgoing intervals. A local edit
rebuilds its cluster and propagates only changed transfer summaries upward.

There are two honest variants:

- an exact `CenterGraphV0` hierarchy whose portal set preserves every finite
  graph shortest path;
- a continuous interval hierarchy whose transfer functions carry candidate
  2 lower/upper bounds and therefore produce a certified answer.

A sparse portal sample without either preservation proof is approximate and
must report a measured or certified bound.

### Implementation shape

- Add `PreparedInterpolatedGridBuilder` and an immutable topology plus mutable
  per-cluster weight/update layer.
- Begin with 8x8, 16x16, and 32x32 binary-friendly clusters.
- Store portal-to-portal transfer summaries in CSR-like arenas.
- On edits, rebuild leaf clusters, compare summary hashes plus numeric bounds,
  and stop upward propagation when the parent-visible summary is unchanged.
- Query with A* over portal summaries, then refine only clusters on the chosen
  corridor and independently validate the final path.

### Failure regimes and gates

Checkerboards and diagonal staircases can put a portal on nearly every boundary
point. Global cost decreases may invalidate many lower bounds. Small maps never
amortize preparation. A moving goal near a cluster corner can trigger excessive
refinement.

Keep only on maps at least 256x256 if preparation amortizes within 64 replans,
local single-cell updates rebuild at most 5% of clusters at p95, warm-query p50
improves 3x over its flat contract-equivalent solver, and retained memory stays
under 128 bytes per cell. Exact/certified parity is mandatory.

## Candidate 6: bidirectional refracting wavefront

### Wild idea

Launch piecewise-linear wavefront intervals from both start and goal. Within a
constant-cost cell, propagate fronts geometrically. At a weighted boundary,
split the admissible angular interval into reflected topology cases and
refracted transmitted intervals. Meet fronts when their cell-local cones
overlap, minimize the combined cost over the overlap, and validate that meeting
path as an incumbent.

Unlike a single-source interval search, two fronts can expose the decisive
weighted corridor before either crosses the whole map. Unlike ray shooting, a
front represents an angular interval and retains a lower envelope, so missed
rays can remain accounted for.

### Contract and stopping

This candidate is certified only if every split front is retained, dominated
by a proven better envelope, or summarized in the global discarded lower
bound. A safe stopping rule is simply candidate 2's `U-L` rule over both open
frontiers and all discarded summaries. Frontier meeting alone is not a proof;
unmet fronts may contain a cheaper path.

Prototype in `src/algorithms/bidirectional_weighted_wavefront.rs`, reuse
candidate 2 interval arithmetic and validation, and expose it only through the
bounded outcome. Record front splits, refraction events, overlap tests, accepted
meetings, forward/reverse work balance, and certificate progress.

Keep as a specialist if, on maps at least 256x256 with endpoint span above 70%
of map diameter, it reaches the same 1.01 certificate 2x faster at p50 and 1.5x
faster at p95 than candidate 2, with no more than 20% memory growth. Otherwise
delete the dual-front complexity.

## Kernel improvements worth testing independently

### Crossed-cell iterator

The current segment integrator scans all internal x and y boundaries, sorts a
vector, and deduplicates it. Replace it with a two-axis parametric grid walk
that advances to the next crossed boundary. It should be `O(number of crossed
cells)`, allocation-free, and return intervals in order. Preserve simultaneous
corner crossings and the floor/boundary ownership convention exactly.

Keep with zero differential cost/legality mismatches over exhaustive tiny and
one million random segments, and at least 2x p50 improvement for short segments
on 512x512 maps. It may be retained for its asymptotic improvement even if
long-diagonal speedup is only 20%.

### Stable queue generations

Every incremental candidate should tag heap entries with a state generation
and stable index. Rebuild when physical entries exceed four times live
inconsistent states. Keep generations if stale pops fall by 50% or runtime
improves 8%; keep stable total ordering regardless because reproducibility is a
correctness aid.

### Allocation-free candidate/path storage

Reuse dense arrays and epoch tags between replans. Use a small path scratch
arena and reverse in place. Keep if allocator calls per warm replan fall to zero
and p50 improves 10% without retained memory above the candidate's gate.

### Batched dirty-cell application

Current trait calls can remain unchanged while the replanner records dirty
cells and applies dependency invalidation once in `replan`. Coalesce multiple
writes to the final state but preserve errors and the final visible grid.

Keep if multi-edit traces reduce stencil/vertex update calls by 30% and p95 by
15%. Single-update traces may regress at most 3%.

### Direct-segment and component certificates

If start-goal direct segment is legal and its cost equals a rigorous lower
bound, return it without search. Euclidean length times global minimum cost is
usually too loose on weighted maps, but a cell-crossing-specific minimum or
uniform-cost proof can certify common open cases. Maintain dynamic 4-connected
components only if update workloads amortize them.

Keep direct certificates if they cover 80% of uniform open cases, make those
cases 3x faster, and add less than 3% overhead elsewhere. Keep dynamic
components only if no-path-heavy traces improve 25% at p95.

## Correctness and quality corpus

### Exhaustive tiny cases

Enumerate all blocked masks up to 3x3 and a deterministic stratified set at
4x4. For each valid endpoint-cell pair use centers, quarter-offsets, near-edge
points, and near-corner points. Enumerate traversal costs `{1,2,7}` on up to two
distinguished cells. Apply every single-cell block/open and cost transition,
then two-step inverse transitions.

Assert:

- independent path validation and recomputed cost;
- exact cold/incremental parity for each declared solver contract;
- start-goal reversal cost symmetry under the spatial cost model;
- translation, reflection, and 90-degree rotation metamorphisms where boundary
  ownership makes them applicable;
- update followed by exact inverse restores the original contract cost;
- no normal result after explicit budget exhaustion;
- candidate 2's lower bound never exceeds a high-precision feasible optimum.

### Named adversarial families

| Family | Purpose |
| --- | --- |
| `ir-open-fractional` | direct certificate, arbitrary endpoint offsets |
| `ir-boundary-owned` | paths on grid lines and exact corner crossings |
| `ir-diagonal-touch` | 4-connected topology versus point contact |
| `ir-single-block` | local obstruction and reopen |
| `ir-weighted-refraction` | optimal crossings away from centers/corners |
| `ir-thin-cheap-band` | long cheap detour versus expensive direct line |
| `ir-expensive-island` | route around or refract through a costly region |
| `ir-checkerboard` | interval/stencil fragmentation worst case |
| `ir-parallel-walls` | repeated local repair and long dependencies |
| `ir-moving-goal-ring` | repeated nearby and distant goal moves |
| `ir-oscillating-door` | heap longevity across 10,000 inverse updates |
| `ir-random-local` | seeded edits in a small moving window |
| `ir-global-rewrite` | restart-favorable anti-thesis |
| `ir-partial-ties` | exact partial-target lexicographic policy |
| `ir-invalid-transitions` | start/goal blocked, reopened, out of bounds |
| `ir-near-tie` | stable floating ordering and recurrence residuals |

### Performance scale matrix

Use dimensions 16, 32, 64, 128, 256, 512, and 1024 where each candidate is
applicable. Cross:

- open density/topology: open, rooms, corridors, sparse rectangles,
  checkerboard, random rectangles, parallel walls, spiral;
- weight pattern: uniform, one expensive island, cheap band, smooth gradient,
  alternating stripes, seeded salt-and-pepper;
- endpoint span: below 10%, 30-60%, and above 70% of diameter;
- endpoint position: centers, random fractional, boundary-near, corner-near;
- update mode: no-op, off-path local, on-path local, cost increase, cost
  decrease, open, block, mixed batch, goal move, global rewrite;
- lifetime: cold, first repair, repair 10, 100, 1,000, and 10,000.

Extend `src/grid_generators.rs` with deterministic interpolated generators and
store generator version, seed, dimensions, blocked count, weight histogram,
component count, dirty bounding box, and endpoint span in every capture. Add a
new versioned pack rather than inflating the tiny API contract fixtures.

## Competitors and oracles

Every report should include contract labels and these rows where applicable:

- frozen current `FieldDStar` center-graph implementation;
- candidate 3 cold exact center graph;
- candidate 3 incremental center graph;
- candidate 1 cold stencil reference;
- candidate 1 incremental stencil;
- `query_interpolated_grid` plus witness only as a foundation cost, never as a
  pathfinding competitor;
- candidate 2 certified boundary intervals on the supported quality subset;
- restart `Dijkstra`/`AStar` on a cell graph as a topology/performance
  reference, explicitly not a continuous-cost oracle;
- candidate 4 portfolio and its clairvoyant lower envelope;
- candidates 5 and 6 only in their qualified scale regions.

For global continuous quality, candidate 2 with a tight certificate is the
oracle. For center-graph implementation correctness, an explicit cold Dijkstra
is the oracle. For stencil implementation correctness, a cold fixed-point
solver using the same stencil is the oracle. Never validate a candidate solely
against its own reconstructed witness.

## Benchmark harness and metrics

Add an `interpolated-replanning` filter to `benches/baseline.rs`, but separate
four timing modes:

1. cold construction plus initialize;
2. prepared initialize;
3. update calls plus replan;
4. replan only after pre-applied dirty batching.

Criterion should measure deterministic scenario-step IDs and black-box the path
cost, outcome kind, and diagnostics. In addition, a fixed-batch runner should
record p50/p95/p99 and lifetime curves because Criterion per-function estimates
hide long-lived heap growth.

Report:

- wall time distribution, throughput in updates/second, and cold/warm split;
- exact outcome parity and contract-relative cost error;
- continuous certified lower/upper bounds and achieved ratio;
- independent path validation and recomputed cost;
- path point count and fractional crossing count;
- contract-specific work counters from the candidate sections;
- update locality and percentage of state invalidated/repaired;
- allocations, peak transient bytes, and retained bytes per cell;
- certificate coverage, rejection reasons, and portfolio choice/regret;
- amortization/break-even replan count for prepared candidates.

Do not compare `visited_nodes` without a semantic label. A center vertex, a
stencil state, and a boundary interval are not equivalent units. Add a
structured diagnostics object to the versioned report rather than overloading
the existing field.

Extend `examples/capture_replan_report.rs` only for correctness evidence. Add a
dedicated timing capture or integrate Criterion estimates through the existing
benchmark capture machinery. The existing `field-d-star-*.json` filenames must
not be overwritten by experimental candidates; include candidate and contract
in new artifact names.

## Cross-candidate ablation protocol

For every accepted change:

1. run contract correctness and independent path validation;
2. run quality against candidate 2 where supported;
3. measure cold, first repair, and long-lived repair independently;
4. compare the single change to the immediately preceding accepted row;
5. retain timing distributions and work counters, not just a summary ratio;
6. rerun all topology/weight/update families before keeping it.

Never combine a new recurrence, queue, segment walker, and certificate in one
performance decision. A fast direct-path family can otherwise hide a broken or
slower repair core.

Primary candidate 1 ablation order:

1. cold recurrence and path extraction;
2. incremental labels with simplest correct heap;
3. dirty batching;
4. generation rejection;
5. dependency compression;
6. crossed-cell iterator;
7. direct certificates;
8. start/goal-rooted orientation;
9. portfolio restart.

Candidate 2 order:

1. exhaustive interval propagation with basic lower bound;
2. outward rounding backend validation;
3. adaptive splits;
4. stationary representatives;
5. dominance;
6. stronger cut/component bounds;
7. dynamic dependency invalidation.

Candidate 3 order:

1. explicit cold graph;
2. heap and direct LOS fast path;
3. row/column run index;
4. prefix/Fenwick cost queries;
5. incremental repair;
6. compressed run relaxation;
7. portfolio restart.

## Staged implementation plan

### Stage 1: freeze semantics and expose evidence gaps

1. Document `CenterGraphV0`, `CellLengthWeightedV0`, topology, boundary
   ownership, and partial/fallback policy in source docs.
2. Preserve the current implementation under a frozen internal candidate.
3. Add contract/quality labels and diagnostics fields to versioned captures.
4. Add Criterion interpolated timing with current FieldDStar.
5. Tighten the fixed-goal fixture assertion so expected no-path does not
   silently accept fallback unless the pack explicitly requests fallback.

Exit: no artifact or public doc implies incrementality or global continuous
optimality without a matching contract.

### Stage 2: independent corpus and segment kernel

1. Add tiny exhaustive, named adversarial, random, and metamorphic cases.
2. Implement a test-only explicit `CenterGraphV0` Dijkstra.
3. Implement the allocation-free crossed-cell iterator and differential-test it
   against the current integrator.
4. Add long-lived update traces and timing/work capture fields.

Exit: injected missing-edge, stale-update, boundary-ownership, and floating tie
faults are caught.

### Stage 3: candidate 3 migration-safe engine

1. Build explicit heap-based cold center graph.
2. Add run/prefix indexes.
3. Add exact incremental repair and cold differential testing.
4. Benchmark local edits, rewrites, cost changes, and goal moves.

Exit: current semantics have a scalable exact implementation and reliable
baseline.

### Stage 4: candidate 1 real Field-D engine

1. Specify and unit-test `FieldStencilV1` minimization.
2. Build the cold recurrence solver and extraction.
3. Differential-test incremental labels after every update prefix.
4. Add dependency compression and heap ablations one at a time.
5. Keep the public default unchanged until candidate 2 quantifies quality.

Exit: exact recurrence parity, validated paths, stable long-lived repair, and
measured local-update gain.

### Stage 5: candidate 2 certification oracle

1. Implement cold boundary intervals with a deliberately loose valid bound.
2. Validate outward rounding against a high-precision test backend.
3. Add adaptive splitting and stronger bounds.
4. Produce certified quality distributions for candidates 1 and 3.

Exit: every accepted small quality case has a reproducible lower/upper bound,
not merely a denser sampled path.

### Stage 6: product selection and adaptive restart

Choose whether `FieldDStar::new()` means `FieldStencilV1` based on the numeric
gates. Add candidate 4 within the chosen contract, train on one corpus half,
freeze thresholds, and report held-out regret. Update `SolverPortfolio` and the
stability matrix only after canonical artifacts are regenerated.

### Stage 7: prepared and wild research

Prototype candidate 5 on large repeated-update maps and candidate 6 on long
weighted queries. Neither may enter automatic dispatch until it meets its own
exact/certified, memory, and held-out performance gates.

## Commands and artifact discipline

Focused existing checks while developing:

```sh
cargo test --test field_d_star_v0
cargo test --test field_d_star_moving_goal_v0
cargo test --test field_d_star_partial_path_v0
cargo test --test field_d_star_fallback_v0
cargo test --test interpolated_replanning_foundation_v0
cargo test --test interpolated_replanning_shared_result_surface_v0
```

New authority commands should become:

```sh
cargo test --test interpolated_replanning_differential_v1
cargo test --test interpolated_replanning_certificates_v1
CONDOR_BENCH_PACKS=interpolated-replanning cargo bench --bench baseline -- \
  --sample-size 30 --warm-up-time 1 --measurement-time 3
cargo run --example capture_replan_report -- field-d-star
```

Every benchmark artifact must record git revision, dirty status, Rust toolchain,
target, CPU, candidate/config version, geometry/cost contract, pack/generator
version, seed, timing mode, requested certificate tolerance, and whether the
result was cold, prepared, incremental, restarted, or budget-exhausted.

Repository hygiene before handoff remains:

```sh
cargo fmt --all
cargo clippy --all-targets --all-features -- -D warnings
```

## Final recommendation

Do not micro-optimize `next_unvisited_node` and present the result as a better
Field D*. First make the semantic layers explicit. Build candidate 3 so Condor
has a fast exact implementation of what it ships today, then build candidate 1
as a genuine incremental edge-interpolation recurrence. In parallel, build the
small certified candidate 2 oracle that can say how close either finite model
comes to the actual weighted continuous optimum.

The desired product state is honest and useful:

- `CenterGraphV0` is migration-compatible and exact for its finite graph;
- `FieldDStar` incrementally repairs a documented interpolation stencil;
- `CertifiedInterpolated` reports a real lower/upper quality bound or explicit
  budget exhaustion;
- partial/fallback policy remains stable and separately versioned;
- benchmark artifacts measure cold work, repair work, lifetime behavior,
  memory, and quality rather than only replaying tiny witness costs.

Only after those foundations should Condor spend complexity on separator
hierarchies or bidirectional refracting wavefronts. Those are credible wild
ideas precisely because the repository will then have the contracts and
oracles needed to falsify them.
