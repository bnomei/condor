# Any-angle grid: from an Anya label to an exact interval solver

## Decision summary

Condor's `Anya` runs a row-interval root-search candidate in
`src/algorithms/anya/`, then certifies every non-trivial public result with the
exact corner-visibility oracle. It no longer forwards to `ThetaStar`, but it is
not a standalone interval solver until its successor-completeness proof and
differential gates pass. Its public `visited_nodes` comes from the exact
supervisor, while [`Anya::inspect`](crate::Anya::inspect) reports the interval
candidate's separate counters.

The current tests prove useful but narrower properties: endpoint preservation,
segment legality according to `has_line_of_sight`, explicit no-path behavior,
the open-field diagonal cost, parity with Theta*, and improvement over 4-way
hop count. They do not prove globally shortest Euclidean paths around blocked
cells. The report label `euclidean-exact` currently describes how returned
segment costs are summed, not an independent optimality certificate.

The independent v0 corner-visibility oracle now lives in
`src/algorithms/any_angle_visibility_graph.rs` with geometry in
`src/any_angle_geometry.rs` and frozen semantics in
`docs/any-angle-geometry-v0.md`. The dedicated correctness corpus is
`fixtures/any_angle_correctness_pack_v0.toml`; the existing benchmark pack
remains performance-oriented and is not proof of Euclidean optimality.

The recommended order is:

| Rank | Candidate | Role | Optimality posture | Recommendation |
| ---: | --- | --- | --- | --- |
| 0 | Exact corner-visibility oracle and discriminating corpus | Correctness prerequisite | Exact for the frozen grid-domain semantics | Build first |
| 1 | Row-interval root search (real Anya) | Default one-shot solver | Exact after differential proof | Primary implementation |
| 2 | Prepared obstacle-corner visibility graph | Repeated queries on one static grid | Exact | Build alongside candidate 1's oracle, promote if it wins |
| 3 | Interval kernel engineering and direct-visibility certificates | Accelerate candidate 1 | Preserves candidate 1 exactness | Layer in measured ablations |
| 4 | Bidirectional interval-cone search | Long, obstructed one-shot queries | Intended exact; exploratory proof burden | Prototype after candidate 1 |
| 5 | Exact workload portfolio | Select one of the exact engines | Exact if dispatch never changes solver contracts | Add only after stable breakpoints |
| 6 | Bounded angular beam intervals | Optional real-time mode | Explicitly bounded/suboptimal | Separate API only; never replace `Anya` silently |

Candidate 0 is deliberately an algorithm as well as test infrastructure. A
sparse visibility graph can be competitive on maps with few obstacle corners,
and it is the cleanest independent oracle for judging a real interval search.
Candidate 1 is the best default bet because its state count follows visible
row intervals rather than every pair of mutually visible corners. Candidate 2
is the best repeated-query bet. Candidates 4 and 6 are the deliberately wild
branches.

### Current disposition: interval rewrite deferred

The current row-run prototype is **not promotable and is deferred for now**.
Its successor kernel does not represent complete observable/taut intervals, so
it can omit a legal direct turning connection and return a longer path. The
smallest confirmed discriminator is blocked mask `000001101` on a 3x3 grid for
`(2,0) -> (0,2)`: the exact witness goes through `(1,2)` with cost
`sqrt(5) + 1`, while the raw interval candidate detours through `(1,1)`.

Do not pursue further local clipping, rounding, or termination patches as a
path to promotion. Resuming this candidate requires a successor-kernel rewrite
with initial observable fans and obstacle-boundary interval splitting at every
expansion, followed by the complete exact-oracle differential suite. Until
then, the visibility oracle is the exact implementation; any interval result
must be labelled experimental or explicitly supervisor-certified rather than
benchmarked or selected as standalone Anya.

This proposal is derived only from Condor code, tests, fixtures, loop records,
and checked-in artifacts. No web research is used.

## Repository-grounded baseline

### Baseline corpus packs

| Pack | Fixture | Role |
| --- | --- | --- |
| v0 | `fixtures/any_angle_benchmark_pack_v0.toml` | Legacy 26-scenario performance pack |
| v1 | `fixtures/any_angle_benchmark_pack_v1.toml` | Frozen historical topology experiments |
| v2 | `fixtures/any_angle_baseline_corpus_v2.toml` | Canonical same-corpus comparison surface |

The v2 corpus (`any-angle-baseline-corpus-v2-alpha`, 21 scenarios) is
generator-backed and checked in with deterministic seeds. Slices:

- `v2-scale`: open-field ladder (32, 64, 128, 256)
- `v2-density`: salt-and-pepper at 0%, 1%, 5%, 15%, 30%, 45%
- `v2-topology`: walls, gates, staircase, checkerboard, rooms/corridors
- `v2-direct-los`: axis and diagonal direct visibility on open grids
- `v2-no-path`: oracle-reachable production-no-path witnesses (Theta*/LazyTheta*
  may report no-path while the oracle finds a legal optimum)

Correctness authority remains
`fixtures/any_angle_correctness_pack_v0.toml` plus the differential families
in `tests/any_angle_exact_oracle_v0.rs` (exhaustive 3x3, stratified 4x4,
seeded grids).

### Solver roles in baseline evidence

| Surface | Role | Exactness posture |
| --- | --- | --- |
| `AnyAngleVisibilityGraphOracle` | Independent correctness authority | Exact for frozen v0 semantics |
| `ThetaStar` / `LazyThetaStar` | Standalone competitors | Legal paths; may be suboptimal vs oracle |
| Public `Anya` | Oracle-supervised certified wrapper | Exact on returned path/cost; not standalone |
| `Anya::inspect` | Raw interval candidate diagnostics | Experimental; not promotion evidence |

Public `Anya` still runs the interval candidate internally, but every
non-trivial public result is replaced by the exact oracle supervisor when
cost or reachability diverges. Benchmark captures therefore label public
`anya` as `oracle-supervised`.

### Metric glossary (capture reports)

Any-angle v2 baseline artifacts use **report `format_version: 2`** with
**`scenario_metadata_version: 1`**. Legacy v0/v1 any-angle captures remain at
`format_version: 1`.

Report-level fields (v2):

| Field | Meaning |
| --- | --- |
| `benchmark_command` | Lane-accurate command (`cargo bench --bench any_angle_v2`, `any_angle_prepared_v2`, or `not measured` for oracle correctness) |
| `evidence_role` | `performance-one-shot`, `correctness-authority`, or `performance-prepared` |
| `capture_environment` | `baseline_git_revision`, `candidate_git_revision`, `rust_toolchain`, `target_triple`, `cpu_model`, `corpus_version` — explicit `null` when unavailable |
| `algorithm_disclaimer` | Honest posture for oracle-supervised `anya` and correctness-only oracle |

Per-scenario `scenario_metadata` (v2, always present on v2 captures):

| Field | Meaning |
| --- | --- |
| `corpus_id`, `scenario_id`, `family`, `slice` | Corpus identity |
| `grid_width`, `grid_height`, `blocked_cell_count` | Materialized grid shape |
| `topology_kind`, `generator_seed`, `generator_version` | Generator metadata (`literal` when hand-authored) |
| `start`, `goal` | Query endpoints |
| `query_mode` | `one-shot` for one-shot captures; prepared scenario outcomes use `warm-repeated` while every prepared measurement records its own `preprocess`, `warm-repeated`, or `warm-batch-32` mode |
| `reachability_expectation` | When known: `oracle_expected_found` plus `source` (`v2-no-path-slice` or `oracle-derived`) |
| `topology_counters` | `boundary_edge_count`, `retained_visibility_vertex_count` (cheap geometry only) |

Outcome and timing fields (meaning unchanged from v1):

- `timing_measured`: `false` for oracle correctness and deferred/unsupported prepared scenarios
- `timing_phase`: `cold-one-shot`, `prepared-preprocess`, `warm-repeated-query`, or `warm-batch-32` when measured
- `timing_ns.slope_point_estimate`: Criterion wall-clock slope (nanoseconds per iteration) when `timing_measured: true`
- `result_found`, `path_cost`, `path_point_count`: solver outcome
- `visited_nodes`: solver-specific counter; must be read with `visited_nodes_label`
- `solver_role`: `standalone`, `oracle-supervised`, or `oracle`
- `solver_diagnostics`: optional, solver-specific counters only when truthful

Never compare `visited_nodes` across solver families without the label:

| Algorithm | `visited_nodes` meaning |
| --- | --- |
| `theta-star` | Non-stale vertex expansions |
| `lazy-theta-star` | Non-stale vertex expansions |
| `anya` (public) | Oracle settled nodes (public search delegates to exact oracle; interval candidate is inspect-only) |
| `visibility-graph-oracle` | Visibility-graph settled nodes (correctness authority; no performance timing) |
| `prepared-any-angle-grid` | Visibility-graph settled nodes on warm prepared query |
| Raw interval candidate (`Anya::inspect` diagnostics only) | Not emitted as a solver result |

Prepared-lane artifact (`capture_prepared_any_angle_v2_report`) adds per-scenario
`prepared_admission` (`measure`, `deferred-heavy`, `unsupported`),
`prepared_admission_detail`, and optional `measurements[]` with phase-labeled
timings and their own `query_mode` for admitted scenarios only. Consumers must
read prepared timing mode from each measurement, not from the scenario outcome.

Do not derive cross-solver memory or scratch proxies from `visited_nodes`.

### Promotion requirements

`examples/evaluate_anya_promotion_gate.rs` is report-only. It declares
`promotable: false` when any of the following hold:

1. Oracle mismatches on correctness pack + bounded v2 smoke slice (short-32
   direct-LOS reachability for standalone solvers; `v2-no-path` excluded from
   that reachability check) + that same short direct-LOS case for
   oracle-supervised `anya`
2. Illegal paths or false no-paths for standalone solvers on those corpora
3. Missing or incomplete v2 same-corpus Criterion captures for
   `theta-star`, `lazy-theta-star`, and `anya`
4. Candidate is oracle-supervised (`anya` today)

Theta* agreement is not correctness evidence. Promotion requires zero oracle
mismatches plus real same-corpus timing captures, not synthetic seed artifacts.

### Public and internal contract

The public lane is small and worth preserving:

- `AnyAnglePathfinder::search(&Grid, AnyAngleSearchRequest)` returns a
  `SearchOutcome<AnyAnglePath, AnyAngleSearchStats>`.
- Requests use `Point2`, but `ThetaStar` accepts only finite non-negative
  coordinates within `1e-9` of integer grid vertices and within the inclusive
  `(width, height)` vertex bounds.
- Returned cost is the sum of `f64` Euclidean segment lengths.
- `AnyAngleSearchStats` exposes only `visited_nodes`.
- `has_line_of_sight` rounds endpoints to integer vertices and scans blocked
  cells with a no-passage-between-two-blocked-cells rule.
- `Anya`, `ThetaStar`, and `LazyThetaStar` are stateless `Copy` types.

A true implementation should keep this entrypoint and endpoint policy in its
first wave. Any prepared-grid or bounded-search surface should be additive.

### What `Anya` does now

`src/algorithms/anya/` implements an experimental row-interval root-search
candidate with flat and cone states, horizontal run preprocessing, and
[`Anya::inspect`](crate::Anya::inspect) diagnostics. The exact supervisor is
required because exhaustive differential tests exposed missing taut successors;
the candidate's popped interval count remains diagnostic-only.

Theta* (the prior forwarding target) for comparison:

- allocates `g_costs` and `parents` for every one of the `(width + 1) *
  (height + 1)` vertices on every query;
- allocates a `Vec<Vertex>` in `neighbors` for every expanded vertex;
- performs one `has_line_of_sight` scan for nearly every relaxed neighbor;
- uses a lazy duplicate `BinaryHeap` with only `f_cost` in its ordering;
- has no closed bitset, so improved vertices may be expanded more than once;
- repeatedly converts dense indices to `Point2` and recomputes square roots;
- reconstructs through parent indices after the goal is popped.

Those are valid Theta* tuning surfaces, but tuning them does not turn the
implementation into Anya and does not add global optimality.

### What the checked-in benchmark says

The pack has 26 scenarios:

- one open 10x10 smoke case;
- one 10x10 wall with eight blocked cells;
- sixteen open 64x64 queries;
- eight 64x64 wall queries, all against the same 56-cell wall layout.

For the checked-in Anya artifact:

| Slice | Scenarios | Median slope | Sum of slopes | Median visited | Total visited |
| --- | ---: | ---: | ---: | ---: | ---: |
| All | 26 | 64.69 us | 7.11 ms | 107.5 | 13,840 |
| Open | 17 | 35.01 us | 0.835 ms | 64 | 1,449 |
| Wall | 9 | 806.10 us | 6.27 ms | 1,567 | 12,391 |

The eight 64x64 wall queries dominate total time. They are useful evidence
that obstruction changes search effort, but one wall topology is not enough
to select an interval algorithm or a preprocessing policy.

The sibling Lazy Theta* artifact contains only the two smoke scenarios, so it
is not a full-pack timing competitor yet. The benchmark harness does execute
all three algorithms over all scenarios, but checked-in coverage is uneven.

### Correctness and benchmark gaps

Before calling any replacement exact, close these gaps:

1. The current pack has no independent exact Euclidean optimal cost for wall
   scenarios. Theta* cannot certify a solver intended to surpass Theta*.
2. There are no corner-touch, one-cell slit, two-blocked-corner pinch,
   staircase, checkerboard, concave obstacle-union, disconnected, or multiple
   equal-optimum any-angle fixtures.
3. `has_line_of_sight` is both production legality code and test validation
   code. A shared bug can approve an illegal candidate path.
4. The fixture schema does not state oracle level, expected cost, expected
   reachability, or a witness path.
5. There is no scale ladder beyond 64x64, no obstacle-density ladder, and no
   corner-complexity control independent of blocked-cell count.
6. `visited_nodes` means vertex pops for Theta*, but would naturally mean
   interval states for Anya. Cross-algorithm comparison needs named counters,
   not one overloaded field.
7. Stateless search folds scratch allocation into every timing. That is fair
   for the current API but insufficient for prepared or workspace-reuse lanes.
8. No report records path point count, LOS calls/cells scanned, pushes, stale
   pops, generated/dominated intervals, or peak frontier.

## Non-negotiable semantic contract

Freeze semantics in tests before building the oracle. Otherwise two correct
algorithms can disagree because “touching a blocked cell corner” was never
defined precisely.

The first exact wave should use these rules:

- The domain is the closed rectangle `[0,width] x [0,height]` minus blocked
  cell interiors.
- Paths are piecewise-linear and endpoints are integer grid vertices accepted
  by the current validation policy.
- A path may run along one blocked-cell boundary and may touch a single
  blocked corner.
- It may not cross a blocked-cell interior.
- It may not pass through a vertex at which the two cells on opposite sides
  of the path are both blocked; this preserves the current no-corner-passage
  intent.
- The exact objective is minimum Euclidean polyline length in that domain.
- Multiple equal-cost path shapes are valid.
- Invalid start/goal is distinct from no path.
- A returned path must start and end exactly at the request points, every
  segment must be legal under an independent validator, and recomputed length
  must equal the reported length within a scale-aware tolerance.

Do not use a fixed `1e-9` comparison for every derived expression. Use one
reviewed geometry policy, for example:

```text
approximately_equal(a, b) = |a-b| <= 1e-12 * max(1, |a|, |b|)
```

Integer orientation and cell-intersection decisions should remain integer
where endpoints are grid vertices. Floating point is then needed for distance
ordering and interval projection, not for deciding whether a segment crosses
a blocked cell interior.

For exact candidates, a goal may terminate when its popped lower-bound key is
no larger than every live state key under the same tolerance policy. A found
path is never accepted solely because it beats Theta*.

## Candidate 0: exact obstacle-corner visibility oracle

### Hypothesis

For a union of axis-aligned blocked cells, a shortest polyline changes
direction only at relevant obstacle-union corners, plus the start and goal.
An explicit visibility graph over those points therefore provides an
independent exact oracle. On sparse maps it may also be a practical solver.

### Algorithm

1. Extract boundary edges of the union of blocked cells by emitting a cell
   edge only when its neighboring cell on the other side is open or outside
   the grid.
2. Join collinear boundary edges into maximal runs.
3. Classify boundary vertices by the local 2x2 occupancy mask. Retain convex
   free-space turning corners; retain ambiguous pinch vertices for validation
   but do not connect through forbidden opposite-blocked masks.
4. Add start and goal.
5. Connect each pair whose segment is legal according to an independent exact
   supercover/intersection predicate.
6. Run A* or Dijkstra with Euclidean edge weights and straight-line heuristic.
7. Reconstruct the corner sequence and optionally elide collinear points.

The brute-force `O(k^2)` graph, where `k` is the number of relevant corners,
is desirable first: it is simple, inspectable, and independent from interval
successor logic. Do not optimize the oracle before it catches candidate bugs.

### Correctness posture

This candidate is accepted as the exact oracle only after a short proof note
in source docs establishes:

- every graph edge is a legal segment;
- every shortest domain path can be tightened so its bends occur at retained
  union-boundary corners;
- the corner classifier does not remove a legal necessary bend;
- the no-passage pinch rule is applied identically to graph construction and
  the declared domain.

For tiny maps, exhaustively enumerate all blocked masks up to 4x4 and compare
the visibility graph against a much denser independent graph containing every
grid vertex. The dense graph is slower but has fewer geometric assumptions.

### Implementation shape

- Add `src/any_angle_geometry.rs` as crate-private shared domain geometry:
  occupancy masks, boundary extraction, exact segment legality, and tolerance
  policy. Do not implement it by calling `has_line_of_sight`.
- Add `src/algorithms/any_angle_visibility_graph.rs` with a crate-private
  oracle first. Export a public solver only if benchmarks justify it.
- Add `tests/any_angle_exact_oracle_v0.rs` for hand-authored cases,
  exhaustive tiny masks, and candidate differential checks.
- Extend `fixtures/any_angle_benchmark_pack_v0.toml` additively with
  `oracle_level`, `expected_found`, `expected_cost`, and optional
  `witness_path`, or create a dedicated correctness pack if preserving report
  format version 1 is preferable.
- Add an offline example `examples/capture_any_angle_oracles.rs` that writes
  expected costs with enough digits and verifies them on readback.

### Instrumentation

- blocked cells, boundary edges, maximal runs, and retained corners;
- visibility pair tests, accepted edges, and cells/runs examined per test;
- settled graph nodes, relaxations, pushes, stale pops, peak frontier;
- build time, query time, graph bytes, and path points.

### Failure regimes and risks

- Checkerboards can produce `k = O(cells)` and make all-pairs visibility
  quadratic.
- Incorrect corner classification can make the oracle confidently wrong.
- A validator sharing boundary extraction with the solver is not fully
  independent. Keep the dense all-vertex oracle for tiny exhaustive cases.
- Boundary-following and pinch semantics are the most likely disagreement
  with current `has_line_of_sight`; resolve them as contract decisions, not
  epsilon tweaks.

### Keep/revert thresholds

The oracle is kept for correctness regardless of speed if it passes all
hand-authored and exhaustive checks. Promote it as a public one-shot solver
only if it beats the real interval candidate by at least 15% geometric mean
on sparse-corner maps with `k <= 256`, with no scenario more than 10% slower
outside Criterion noise. Otherwise retain it as test/offline infrastructure.

## Candidate 1: true row-interval root search

### Hypothesis

Theta* spends work on individual grid vertices and repeated LOS scans. A true
Anya-family search can represent a whole contiguous visible interval on one
row together with a root point. Its A* key lower-bounds every path through
that interval, and dominance can discard weaker states before they create
vertex-scale churn.

### State and key

A private state can be represented as:

```text
IntervalState {
    row: u32,
    left: RationalOrF64,
    right: RationalOrF64,
    root: GridVertex,
    root_g: f64,
    predecessor: StateId,
    kind: Flat | Cone,
}
```

`[left,right]` is a contiguous reachable interval on one horizontal grid line.
The root is the last mandatory turning point. `root_g` is the exact best known
cost to the root. The lower bound is:

```text
root_g + min_{p in interval}(distance(root,p) + distance(p,goal))
```

The minimizing `p` is either the intersection of the root-goal segment with
the row when that point lies in the interval, or one of the two interval
endpoints. This can be computed without sampling the interval.

### Successor construction from first principles

For a popped state:

1. Clip its root-to-interval visibility cone against maximal open runs on the
   adjacent row.
2. Each nonempty clipped span becomes a same-root cone successor.
3. Where the cone hits a blocking boundary, create a turning successor rooted
   at the responsible convex corner and project the remaining visible span.
4. Split at obstacle corners, grid boundary contacts, and forbidden pinch
   masks so no interval contains points with different legality.
5. If the goal lies on the interval or inside the visible cone, emit a goal
   candidate with exact segment cost.
6. Normalize touching successors with the same row, root, predecessor cost,
   and legality class.

Precompute maximal open horizontal runs and per-vertex 2x2 occupancy masks for
the query. That makes clipping proportional to crossed runs rather than the
full row width.

### Dominance and termination

A state `A` may dominate `B` only when:

- they have the same root and row;
- `A.interval` contains `B.interval`;
- `A.root_g <= B.root_g` under the reviewed comparison policy; and
- their endpoint obstacle/pinch classifications agree.

Do not merge merely overlapping intervals with different roots. Their future
turn costs differ. Do not close a state by `(row,left,right)` alone.

Maintain the best complete goal cost. Stop when the minimum live lower bound
cannot improve it. Reconstruct through state predecessors and roots, then
remove duplicate and collinear points only after an independent legality and
cost recheck.

### Correctness and optimality posture

Candidate 1 is not declared exact because it is called Anya. It earns exact
status through all of the following:

- a source-level invariant note for interval meaning, successor completeness,
  admissible lower bound, dominance safety, and goal termination;
- exact cost parity with Candidate 0 on every deterministic fixture;
- exhaustive parity on every accepted endpoint pair for all blocked masks up
  to at least 4x4;
- deterministic random differential tests on 5x5 through 16x16 maps;
- independent segment validation of every returned path;
- metamorphic tests for horizontal/vertical reflection, 90-degree rotation,
  start-goal reversal, and uniform coordinate translation inside a padded
  map.

If the interval implementation initially handles only integer endpoints, that
matches the live contract. Do not widen to arbitrary `Point2` until the
geometry and oracle both support it.

### Implementation shape

- Rewrite `src/algorithms/anya.rs`; retain the public zero-sized `Anya` type
  and `AnyAnglePathfinder` implementation.
- Add private submodules under `src/algorithms/anya/` if the implementation
  exceeds one readable file:
  - `state.rs` for IDs, keys, heap ordering, and predecessor arena;
  - `runs.rs` for horizontal run preprocessing;
  - `successors.rs` for cone projection and turning successors;
  - `diagnostics.rs` for counters;
  - `geometry.rs` only for interval-specific operations, reusing the
    independent domain policy from `src/any_angle_geometry.rs`.
- Keep `src/any_angle.rs` source-compatible in wave 1. Add diagnostics through
  `Anya::inspect(grid, request)` or a private feature-gated hook rather than
  overloading `visited_nodes`.
- Set `visited_nodes` to popped, non-stale interval states and document that it
  is solver-local, not comparable to Theta* vertex pops.
- Extend `tests/anya_v0.rs` for public compatibility, while putting exactness
  and differential volume in `tests/any_angle_exact_oracle_v0.rs`.
- Extend `benches/baseline.rs` and report capture with a distinct temporary
  `anya-interval-candidate` name until it passes exactness. Rename the stable
  public capture to `anya` only when the forwarding implementation is gone.

### Instrumentation

Normal search should keep only the existing public count. An inspect mode
should record:

- states generated, pushed, popped, stale, expanded, and goal-producing;
- flat versus cone states and successors;
- interval splits, same-root merges, and dominated states;
- rows/runs crossed by projection;
- direct goal tests and accepted goal improvements;
- heap peak, state-arena bytes, run-index bytes, and scratch allocations;
- geometry predicate counts and floating comparison near-ties;
- final path points and independent validation cells/edges touched.

Derived metrics: ns/expanded interval, generated/expanded ratio,
dominance-hit rate, intervals per obstacle corner, bytes/cell, and
candidate/Theta* cost ratio.

### Failure regimes and risks

- Dense alternating obstacles may fragment every row and create many
  intervals.
- A subtle missing turning successor produces plausible but suboptimal paths.
- Overaggressive interval merging is a correctness bug, not a performance
  tradeoff.
- `f64` interval endpoints can make logically identical states fail to merge.
  Prefer integer/rational representations for projected boundary contacts
  where practical, or canonicalize against obstacle corners and rows.
- Open maps may be dominated by preprocessing unless direct visibility is
  checked first.
- Tiny maps may remain faster with the existing Theta* loop even when interval
  search expands fewer logical states.

### Keep/revert thresholds

Hard gate: zero reachability, validity, or optimal-cost mismatches against the
oracle; zero metamorphic failures; no panic on every 4x4 mask/endpoint pair.

Keep as Condor's `Anya` implementation if it meets all hard gates and:

- improves full-pack geometric-mean runtime by at least 20% versus current
  `Anya`/Theta*;
- improves the wall-family geometric mean by at least 30%;
- has no open-family regression above 10%;
- uses no more than 2x Theta* peak scratch bytes on the 64x64 pack;
- reduces expanded logical states by at least 40% on at least three of the
  new obstruction families.

If exact but slower, keep it as `ExactAnyaCandidate` behind tests while
Candidate 3 attacks kernel costs. Do not silently revert the correctness work
to a forwarding wrapper.

## Candidate 2: prepared obstacle-corner visibility graph

**Status: implemented (repeated-query specialist).** This surface is additive;
it does **not** replace one-shot `Anya`, `ThetaStar`, or
`AnyAngleVisibilityGraphOracle` routing and must not be selected implicitly by
default dispatch.

### Hypothesis

Many applications ask many paths on one static grid. The current stateless
trait rebuilds all scratch and repeats all LOS work for each query. A prepared
graph can extract the obstacle-union boundary once, precompute corner-to-corner
visibility, and answer each query by overlaying start/goal edges.

### Exactness basis

Exactness inherits Candidate 0's frozen v0 semantics:

- preprocess retains [`retained_visibility_vertices`](crate::any_angle_geometry::retained_visibility_vertices)
  (all in-bounds grid vertices today, not corner-only reduction);
- static edges use the independent `segment_is_legal` predicate;
- each query validates endpoints with the same v0 contract, tests direct
  start–goal visibility, overlays query-local endpoint edges, runs deterministic
  Dijkstra, reconstructs, elides collinear points, and validates the path;
- no fallback to Anya, Theta*, or a different legality predicate.

Parity is enforced against `AnyAngleVisibilityGraphOracle` on the correctness
pack, v2 corpus slices, mixed/repeated batches, and an optional exhaustive 3×3
differential (`tests/prepared_any_angle_v0.rs`, grouped under `tests/any_angle.rs`).
Prepared-path segment checks also validate the independent sampling predicate,
with focused regressions against `AnyAngleSamplingReferenceOracle`.

### Public API

- [`PreparedAnyAngleGridBuilder`](crate::PreparedAnyAngleGridBuilder) /
  [`PreparedAnyAngleGrid`](crate::PreparedAnyAngleGrid) in
  [`src/prepared_any_angle.rs`](../src/prepared_any_angle.rs)
- [`PreparedAnyAngleGridBuildError`](crate::PreparedAnyAngleGridBuildError) when
  conservative preflight limits are exceeded (node count, possible directed-edge
  count, retained-byte budget, CSR `u32` index capacity)
- Queries reuse [`AnyAngleSearchRequest`](crate::AnyAngleSearchRequest) and
  [`AnyAngleSearchResult`](crate::AnyAngleSearchResult)
- Build diagnostics: `prepared_nodes`, `directed_edges`, `retained_bytes`,
  `visibility_checks`, `accepted_undirected_edges`, `boundary_edges`
- Query diagnostics: `endpoint_visibility_tests`, `endpoint_accepted_edges`,
  direct-LOS flags, `settled_nodes`, `pushes`, `stale_pops`, `path_point_count`
- `AnyAngleSearchStats.visited_nodes` reports **visibility-graph settled nodes**
  for this lane; do not compare that counter to Theta*/Anya `visited_nodes`
  as equivalent work.

### Algorithm

Preprocess:

1. Clone the grid into an owned immutable snapshot.
2. Build Candidate 0's retained vertex set and exact legal visibility graph.
3. Store edges in CSR form with Euclidean weights.

Query:

1. Validate endpoints with the frozen v0 contract.
2. Return immediately on start equals goal or direct legal start–goal visibility.
3. Overlay query-local edges from supplemental endpoints to visible prepared
   nodes (prepared endpoints reuse CSR edges). The retained node slice and CSR
   remain immutable: reconstruction resolves prepared indices against that slice
   and retains at most the zero-to-two supplemental endpoint points. Query work
   still allocates Dijkstra state, an O(V) query-local overlay index table, and
   sparse overlay edge lists.
4. Run deterministic Dijkstra directly on the prepared CSR plus the sparse
   overlay edges (the query-local overlay table does not mutate the prepared
   map).
5. Reconstruct and independently validate the path.

Not yet implemented: connected-component precheck, spatial bins for overlay
pruning.

### Preprocess admission policy

Preflight rejects unsupported graphs **before** all-pairs visibility enumeration:

| Limit | Constant | Admits | Rejects |
| --- | --- | --- | --- |
| Node count | [`PREPARED_ANY_ANGLE_NODE_BUDGET`](crate::PREPARED_ANY_ANGLE_NODE_BUDGET) = 10,000 | open 64×64 (4,225 nodes) and smaller v2 scenarios | open 128×128 (16,641) and open 256×256 (66,049) |
| Directed-edge upper bound | [`PREPARED_ANY_ANGLE_DIRECTED_EDGE_BUDGET`](crate::PREPARED_ANY_ANGLE_DIRECTED_EDGE_BUDGET) = 32M (`n·(n−1)`) | open 64×64 (~17.8M) | open 128×128 (~277M) |
| Retained bytes | [`PREPARED_ANY_ANGLE_RETAINED_BYTES_BUDGET`](crate::PREPARED_ANY_ANGLE_RETAINED_BYTES_BUDGET) = 256MB | open 64×64 (~214MB CSR upper bound) | open 128×128 (~3.1GB) |
| CSR `u32` capacity | [`PREPARED_ANY_ANGLE_CSR_U32_INDEX_LIMIT`](crate::PREPARED_ANY_ANGLE_CSR_U32_INDEX_LIMIT) | indices below `u32::MAX` | open 256×256 neighbor indices (~4.36B) |

Unsupported scenarios return typed [`PreparedAnyAngleGridBuildError`](crate::PreparedAnyAngleGridBuildError)
variants instead of attempting quadratic work or overflowing CSR storage.

Safe-to-build is not the same as default-measurable. The default Criterion lane
also applies [`PREPARED_ANY_ANGLE_DEFAULT_BENCHMARK_NODE_BUDGET`](crate::PREPARED_ANY_ANGLE_DEFAULT_BENCHMARK_NODE_BUDGET)
= 2,000 retained nodes. In particular, open 64×64 is safe only as explicit
heavy evidence; it is deferred from default repeated-preprocess measurements.

### Benchmark lane

Focused v2 measurements live in `benches/any_angle_prepared_v2.rs`. This lane
measures **only default-measurable scenarios**; it is not whole-v2 evidence.
Safe-but-heavy scenarios (including open 64×64) are reported as
`deferred-heavy` and excluded from default preprocess/query/batch timings.
Unsupported scenarios (open 128×128, open 256×256, and any future graph
exceeding the preflight limits) are also reported and excluded.

```sh
just bench-any-angle-prepared-v2 -- --sample-size 30 --warm-up-time 1 --measurement-time 3
```

Criterion IDs:

- `prepared-any-angle-grid-preprocess/{admitted-v2-scenario}`
- `prepared-any-angle-grid-repeated-query/{admitted-v2-scenario}` — CSR search
  over immutable retained topology plus query-local Dijkstra/overlay scratch;
  repeated identical in-bounds requests
- `prepared-any-angle-grid-batch-32/{admitted-v2-scenario}` — 32 validated
  identical requests per iteration

Deferred-heavy and unsupported scenarios are emitted as an explicit admission
report to stderr rather than Criterion measurements. Measure a deferred-heavy
scenario only through a separately scoped evidence run; do not fold it into a
default-lane comparison.

Report **`build + Q·query`** amortization on admitted scenarios; a repeated-query
win alone is not sufficient evidence.

### Instrumentation

- preprocess: `PreparedAnyAngleBuildDiagnostics` (`retained_bytes`, node/edge counts)
- query: `PreparedAnyAngleQueryDiagnostics` (overlay tests/edges, Dijkstra counters)
- performance gates below remain **open** until captures justify promotion

### Risks and failure regimes

- **Dense graph blow-up:** all-grid-vertex retention yields `Θ(V²)` visibility
  tests and edges for `V = (width+1)(height+1)`; checkerboard and high-density
  maps dominate `retained_bytes` and preprocess time.
- A static prepared type owns a cloned `Grid`; rebuild when topology changes.
- Open maps still pay full vertex retention until corner-only optimality is proven.
- One-shot users should not pay preprocessing through hidden dispatch.

### Keep/revert thresholds (not yet evaluated)

Promotion still requires measured evidence:

- exact parity on the complete oracle matrix (correctness pack + v2 slices);
- warm-query geometric mean at least 2× one-shot Candidate 1 on batches ≥ 64;
- break-even by 32 queries (sparse/medium) or 128 queries (dense corners);
- resident storage below 64 bytes per walkable cell and 24 bytes per directed edge;
- p99 no more than 2.5× p50 on a fixed query batch.

If graph density violates the memory gate, a sparse-corner admission policy with
**explicit** fallback to one-shot solvers remains future work; the current
implementation does not auto-dispatch.

## Candidate 3: exact interval kernel engineering

This candidate is a set of independently ablated improvements to Candidate 1,
not a license to weaken it.

### 3A. Direct-visibility and component certificates

Before run preprocessing, validate endpoints and test start-goal visibility.
If visible, the straight segment is globally shortest by the triangle
inequality. Return it immediately. If a cheap precomputed free-space component
index proves separation, return no path.

Keep direct LOS if it reduces open-family time by at least 60% and adds less
than 3% to obstructed cases. Keep a component precheck only on a prepared
surface or if one-shot construction amortizes on no-path-heavy scale cases.

### 3B. Allocation-free run scanning

Build horizontal open-run IDs in dense row-major arrays and use an arena with
epoch clearing for states, best labels, and predecessor links. Replace
per-successor `Vec` construction with callbacks or a small fixed buffer that
spills only on fragmentation.

Keep if it improves full-pack geometric mean by 10% beyond the clear
Candidate 1 baseline with no scratch growth above 4 bytes/cell.

### 3C. Stable total heap keys and generation rejection

Use a total key `(lower_bound, root_g, row, left, right, root_index,
generation)` with reviewed finite-value handling. Track the best generation
per canonical state so stale entries are rejected without recomputing complex
geometry. Never use `partial_cmp(...).unwrap_or(Equal)` for NaN-capable state.

Keep generation tracking if stale pops exceed 5% on any target family and the
change reduces that family by at least 8%. The stable tie key is kept for
determinism even if runtime-neutral.

### 3D. Visibility-cone memoization

Memoize projections keyed by `(root_corner, source_row, source_run,
direction)`. This is most useful when many states share a root. Cache only
topological clipping results; query-specific `g` and goal lower bounds remain
outside the cache.

Keep if hit rate exceeds 30%, target-family time improves by 12%, and cache
memory stays under 16 bytes/cell. Otherwise revert it; hash lookup can cost
more than a short scan.

### 3E. Integer squared-distance ordering filter

For comparisons that only need to reject obviously worse candidates, compare
integer squared distances first and call `sqrt` only for close candidates or
the final accumulated label. This cannot replace sums of Euclidean lengths,
whose ordering is not generally preserved by squaring each term.

Keep only if `sqrt` calls fall by at least 40% and runtime improves by 5% with
zero ordering changes in a recorded near-tie corpus.

## Candidate 4: bidirectional interval-cone search

### Wild idea

Run exact interval/root search simultaneously from start and goal. Instead of
waiting for both searches to reach the same grid vertex, detect when a forward
visible interval and reverse visible interval overlap on a row or when their
visibility cones can connect directly. The overlap gives a continuous family
of possible meeting points; minimize the two-root distance sum analytically
over that overlap to update a complete-path incumbent.

### Why it might win

Long wall mazes make the current search explore large one-sided plateaus. Two
fronts may discover the decisive corridor/gap sooner, and interval overlap is
a richer meeting certificate than vertex equality.

### Exact stopping rule

Each frontier retains its own admissible minimum key. A safe first stopping
rule is conservative: stop only when

```text
min_forward_key + min_reverse_root_g >= best_complete_cost
and
min_reverse_key + min_forward_root_g >= best_complete_cost
```

with lower bounds defined precisely for the unmatched half. A tighter rule is
possible, but it must be derived and differential-tested; do not borrow a
vertex-graph bidirectional rule without proving it for interval states.

Meeting candidates must be legal continuous connections, not merely
overlapping x-ranges. If roots lie on opposite sides of a blocked boundary,
the overlap can be geometrically misleading.

### Implementation shape

- Prototype as `src/algorithms/bidirectional_anya.rs`, reusing Candidate 1's
  run index, state arena, successor generator, and geometry policy.
- Keep it crate-private and benchmark-name-only at first.
- Add meeting diagnostics: interval overlaps tested/accepted, cone-to-cone
  connections, first incumbent, incumbent improvements, and forward/reverse
  work balance.
- Test start-goal reversal especially hard; the solver should return equal
  costs and swapped-valid paths.

### Risks and failure regimes

- Double state and heap setup hurts small/open maps.
- Interval meeting math and stopping proofs are substantially harder than the
  one-direction algorithm.
- Narrow corridors may force both sides to do almost the entire work.
- An imbalanced expansion policy can starve the useful frontier.

### Keep/revert thresholds

Keep as a specialist only with exact parity and if, on maps at least 256x256
with endpoint span at least half the map diameter, it improves geometric-mean
runtime by 25%, p95 by 20%, and expanded intervals by 30% over Candidate 1.
No target case may regress more than 15%. Otherwise retain the one-direction
engine and delete the duplicate complexity.

## Candidate 5: exact workload portfolio

### Idea

Once Candidate 1 and Candidate 2 have stable evidence, select without changing
semantics:

- direct visible: return the straight segment;
- prepared grid with admitted sparse graph: query Candidate 2;
- one-shot or dense-corner grid: Candidate 1;
- optional long-query specialist: Candidate 4 only inside its measured region.

The dispatcher must use pre-search features only: dimensions, blocked count,
retained corner count, run count, endpoint span, direct visibility, and whether
a prepared structure already exists. Never run two full solvers and keep the
shorter result in the production default; that hides doubled latency and makes
the benchmark policy dishonest.

### Implementation and policy training

- Add a deterministic `AnyAnglePolicyProfile` with named thresholds, not a
  learned black box.
- Record which solver was selected and why in inspect output.
- Derive thresholds from a training half of the corpus; freeze them; report a
  held-out half by family and size.
- Compare the profile against the best single exact solver and a clairvoyant
  per-query lower envelope.

### Keep/revert thresholds

Keep automatic dispatch only if it recovers at least 70% of the gap between
Candidate 1 and the clairvoyant exact lower envelope, improves held-out
geometric mean by at least 12%, and has no held-out family regression above
8%. Otherwise expose explicit prepared/one-shot choices and keep policy out of
the default.

## Candidate 6: bounded angular beam intervals

### Wild bounded alternative

For callers that value a strict expansion or latency budget more than exact
optimality, retain only the best `B` interval states per angular sector around
the goal. Every discarded state's admissible lower bound is recorded. If a
path of cost `C` is found and the smallest discarded lower bound is `L`, the
result can report an empirical certificate `C / L` when `L > 0`.

This is not the public `AnyAnglePathfinder` result today because that result
has no incomplete/bounded status and callers could mistake a budgeted answer
for the exact default. Add a separate API such as:

```text
BoundedAnyAngleOutcome::Found { path, lower_bound, proven_ratio }
BoundedAnyAngleOutcome::NoPathProven
BoundedAnyAngleOutcome::BudgetExhausted { incumbent, lower_bound }
```

Beam width alone does not guarantee a fixed approximation ratio. The reported
ratio is valid only if the implementation preserves the minimum lower bound of
every pruned state and the underlying successor set is complete.

### Benchmark and gates

Sweep `B in {4, 8, 16, 32, 64}` and angular sectors in `{8, 16, 32}`. Compare
to exact Candidate 1 on cost ratio, expansions, p95 latency, budget-exhausted
rate, and certificate tightness.

Keep as an explicit experimental surface if it achieves at least 2x p95 speed
at a measured 1.02 maximum cost ratio on 99% of the bounded corpus, never
understates its certified ratio, and reports budget exhaustion instead of
false no-path. It must never replace exact `Anya` or be selected implicitly by
the exact portfolio.

## Benchmark corpus required to choose honestly

### Correctness corpus

Create deterministic small families with exact expected results:

| Family | Purpose |
| --- | --- |
| `aa-open` | direct visibility, axes, diagonals, start equals goal |
| `aa-single-cell` | four corner approaches and boundary following |
| `aa-pinch` | opposite blocked corners and forbidden point passage |
| `aa-slit` | one-cell and one-vertex-width passages |
| `aa-staircase` | repeated convex turns and interval fragmentation |
| `aa-concave-union` | corner extraction from joined blocked cells |
| `aa-symmetric` | multiple equal-cost routes; cost not path shape |
| `aa-disconnected` | explicit no-path |
| `aa-boundary` | world-edge travel and obstacle contact |
| `aa-near-tie` | floating ordering and deterministic tolerance |

Run exhaustive blocked masks up to 4x4. To control runtime, enumerate all
start/goal pairs for masks up to 3x3 and a deterministic stratified subset for
4x4, always including boundary vertices, pinch-adjacent vertices, and the
farthest pair. Persist failing seeds/masks as named regression fixtures.

### Performance corpus

Add a generator-backed scale matrix:

- dimensions: 32, 64, 128, 256, 512, and 1024;
- blocked density: 0%, 1%, 5%, 15%, 30%, and 45%;
- endpoint span: short (<10% diameter), medium, and long (>70%);
- query mode: one-shot, workspace-reuse, 32-query, and 256-query static-grid
  batches.

Families must vary topology rather than just density:

- open and nearly open;
- one long wall with gaps at the end/middle/multiple positions;
- parallel walls and alternating gates;
- rooms and doors;
- staircases and diagonal ribbons;
- sparse rectangles with few union corners;
- checkerboards and salt-and-pepper fragmentation;
- long corridors, spirals, and cul-de-sacs;
- random rectangles at fixed corner count;
- same blocked count with low versus high union-boundary complexity;
- reachable and disconnected pairs.

Use `src/grid_generators.rs` for reproducible construction where it fits and
extend it with seeded any-angle topology generators rather than committing
huge literal blocked-cell arrays. Store generator kind, version, seed,
dimensions, blocked count, boundary-run count, and corner count in captures.

### Competitors

Every performance report should include:

- current forwarding `Anya` as a frozen baseline during development;
- `ThetaStar` directly;
- `LazyThetaStar` on the full pack after correctness gating;
- Candidate 0 one-shot visibility graph;
- Candidate 1 interval Anya;
- Candidate 2 preprocess and warm query separately;
- Candidate 4 where applicable;
- Candidate 6 only in bounded-mode reports.

For exactness, Candidate 0 is the oracle. Theta* and Lazy Theta* are
competitors, not global-optimality oracles.

### Metrics and report changes

Continue Criterion slope and confidence intervals, and add:

- p50/p95/p99 for fixed deterministic query batches;
- preprocess time, cold query, warm query, and break-even query count;
- exact found/cost parity and maximum absolute/relative cost error;
- path point count and independent validation time;
- solver-specific expansion/generation/queue/geometry counters;
- peak and retained bytes;
- topology features: blocked cells, boundary runs, relevant corners, open
  runs, and connected components.

Do not compare `visited_nodes` across solver families without its semantic
label. Add a report diagnostics object rather than changing the meaning of the
existing top-level field silently.

## Ablation matrix

Candidate 1 should be benchmarked in this sequence, each against the previous
accepted row:

1. Correct interval search, no direct-LOS fast path, simple heap, no cache.
2. Direct-LOS certificate.
3. Precomputed horizontal runs versus on-demand row scan.
4. Allocation-free successor emission.
5. Dominance disabled/enabled, with generated-state effect recorded.
6. Generation-aware stale rejection.
7. Cone memoization disabled/enabled.
8. Squared-distance rejection filter disabled/enabled.

Candidate 2:

1. all-pairs graph versus angular/spatially binned edge discovery;
2. binary heap versus reused workspace;
3. component precheck disabled/enabled;
4. CSR versus adjacency vectors;
5. full graph versus sparse-corner admission/fallback.

Candidate 4:

1. alternating fronts versus minimum-key front;
2. vertex-only meetings versus interval-overlap meetings;
3. conservative stopping rule versus any tighter proved rule;
4. balanced versus adaptive work split.

Never combine two unmeasured optimizations in one keep/revert decision. Record
cost parity and memory in every ablation, not only timing.

## Staged implementation plan

### Stage 1: freeze semantics and expose the false baseline

1. Add source docs to `Anya` stating explicitly that the current type forwards
   to Theta* and is not yet an independent interval implementation.
2. Add a test asserting the current delegation equivalence only as a temporary
   baseline marker; mark it for deletion when Candidate 1 lands.
3. Define independent boundary/pinch legality in correctness documentation.
4. Add full-pack Lazy Theta* capture so all current competitors have equal
   evidence.

Exit: docs and artifacts no longer imply that current `Anya` is independently
optimal.

### Stage 2: exact oracle and corpus

1. Implement independent segment legality and obstacle-union corner
   extraction.
2. Implement the brute-force visibility graph.
3. Add hand-authored and exhaustive tiny differential tests.
4. Extend fixture/report oracle fields and capture exact expected costs.
5. Add scale/topology generators and topology metadata.

Exit: the oracle catches intentionally injected missing-edge, bad-corner, and
pinch-passage faults.

### Stage 3: clear interval Anya

1. Implement run preprocessing and canonical state arena.
2. Implement flat/cone successors without dominance.
3. Prove and test lower bound and goal termination.
4. Add conservative same-root dominance.
5. Differential-test before benchmarking.

Exit: zero mismatches on exhaustive, random, metamorphic, and fixture matrices.

### Stage 4: kernel ablations

Add Candidate 3 improvements one at a time, recapture all exactness gates after
each, and retain only threshold winners.

Exit: Candidate 1 meets the default keep thresholds or has a clear per-metric
profile explaining why it does not.

### Stage 5: prepared exact search

Build Candidate 2 from the already trusted oracle graph. Measure one-shot
build, warm query, memory, and break-even counts. Add public API only after the
admission/fallback policy is stable.

### Stage 6: exploratory branches

Prototype bidirectional interval cones and bounded angular beams as separate
types. Neither may complicate the default exact implementation until it meets
its own gates.

### Stage 7: exact portfolio and product integration

Freeze a held-out policy, update `SolverPortfolio` rationale to distinguish
one-shot from prepared workloads, recapture canonical artifacts, and remove
the temporary delegation marker.

## Commands and artifact discipline

Focused correctness during development:

```sh
just test-any-angle
```

Safe metadata/capture validation (no Criterion measurements required):

```sh
just bench-compile-one any_angle_v2
just bench-compile-one any_angle_prepared_v2
just test-any-angle-case any_angle_benchmark_capture_v2
```

Full v2 baseline capture (run measurements only when collecting real evidence):

```sh
just bench-any-angle-v2 -- \
  --sample-size 30 --warm-up-time 1 --measurement-time 3
cargo run --example capture_benchmark_report -- any-angle-v2 theta-star
cargo run --example capture_benchmark_report -- any-angle-v2 lazy-theta-star
cargo run --example capture_benchmark_report -- any-angle-v2 anya
cargo run --example capture_benchmark_report -- any-angle-v2 visibility-graph-oracle
just bench-any-angle-prepared-v2 -- \
  --sample-size 30 --warm-up-time 1 --measurement-time 3
cargo run --example capture_prepared_any_angle_v2_report
cargo run --example evaluate_anya_promotion_gate
just test-any-angle
just test-oracle exhaustive_3x3_anya_matches_oracle
```

Legacy v0 capture remains available via `any-angle` pack kind; v2 is the
canonical baseline comparison surface. The exact oracle capture records
correctness and diagnostics only (`timing_measured: false`); do not rank it as
a performance winner.

Do not claim new benchmark numbers unless Criterion captures were run and JSON
artifacts were checked in. Format v2 reports record git/toolchain/target/CPU
when available and label cold, warm, or prepared phases explicitly.

Repository hygiene before handoff remains mandatory:

```sh
cargo fmt --all
cargo clippy --all-targets --all-features -- -D warnings
```

## Final recommendation

Do not spend the next wave micro-optimizing `src/algorithms/anya.rs`; it has no
algorithm to optimize. First build an independent exact corner-visibility
oracle and a corpus that distinguishes global optimality from legal Euclidean
path length. Then replace the forwarding body with a clear row-interval/root
search and benchmark its kernel in ablations. Reuse the oracle graph as a
prepared multi-query contender. Only after those two exact engines are stable
should Condor explore bidirectional interval cones or an automatic portfolio.

The outcome should be product-honest: `Anya` means an independently tested
interval solver, `PreparedAnyAngleGrid` means amortized exact static-grid
queries, and any latency-budgeted beam search reports its bound explicitly
instead of masquerading as the exact default.
