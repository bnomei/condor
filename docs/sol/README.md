# Solver research index

This directory contains repository-derived research proposals for every row in
`SolverPortfolio::catalog()`. The proposals are experiment plans, not accepted
performance claims or promises that a candidate will replace the current public
surface. They deliberately include exact, prepared, adaptive, and bounded ideas;
only candidates which preserve the declared public contract may replace an exact
default.

The canonical mapping below follows `src/solver_portfolio.rs`. In particular,
`UseNow` and `Watch` are public-readiness labels, not proofs of algorithmic
optimality. That distinction matters for Anya, TRA*, D* Lite, and Field D*, whose
current implementations have narrower algorithmic or evidence postures than
their names may suggest.

## Canonical portfolio map and first experiments

| `SolverUseCase` / slug | Current `SolverSurface` | Status | Proposal | Prime candidates from the proposal | First implementation experiment |
| --- | --- | --- | --- | --- | --- |
| `StaticUnweightedGrid` / `static-unweighted-grid` | `AStar` via `Pathfinder` | `UseNow` | [Static unweighted grid](static-unweighted-grid.md) | Bounded A* with an exact broad-frontier escape; uniform monotone-bucket A*; bit-parallel bidirectional wavefront | On one index-native A* core, measure direct-index neighbors, dense state, and then the monotone bucket independently. Use that core for a bounded A* probe with clean-restart `BidirectionalBfs` before attempting bitwave. |
| `WeightedGrid` / `weighted-grid` | `Dijkstra` via `Pathfinder` | `UseNow` | [Weighted grid](weighted-grid.md) | Index-native adaptive integer Dijkstra; bidirectional radix Dijkstra; fixed-goal reverse distance field | Land `weighted-dijkstra-index-hotpath-v0`: diagnostics, allocation-free index neighbors, and cold-versus-reused workspace measurement, with no priority-queue change. Add radix and bounded Dial only after parity. |
| `DynamicGridReplanning` / `dynamic-grid-replanning` | `DStarLite` via `GridReplanner` | `UseNow` | [Dynamic grid replanning](dynamic-grid-replanning.md) | Exact integer incremental core with certified fast paths; damage-adaptive repair/restart portfolio; support-counted shortest-path DAG | After refreshing the stale/capture-only baseline, isolate exact integer labels, a generation-aware queue, nonallocating neighbors, no-path state preservation, and reconstruction changes as separate ablations. |
| `AnyAngleGrid` / `any-angle-grid` | `Anya` via `AnyAnglePathfinder` | `UseNow` | [Any-angle grid](any-angle-grid.md) | Real row-interval/root search; prepared obstacle-corner visibility graph; exact interval-kernel improvements. Bidirectional interval cones are the first wild branch. | First implement the independent corner-visibility oracle and discriminator corpus. Only then implement the simplest no-dominance row-interval search and differential-test it before optimizing its kernel. |
| `ExactPolygonalScene` / `exact-polygonal-scene` | `VisibilityGraph` via `PolygonPathfinder` | `UseNow` | [Exact polygonal scene](exact-polygonal-scene.md) | Indexed lazy reflex-visibility A*; prepared static tangent graph with endpoint overlay; TFS-incumbent plus exact lazy-VG proof | Extract the shared instrumented geometry core, then benchmark a conservative edge index by itself against the full scene predicate. Add direct visibility and lazy Euclidean A* only after the indexed predicate has zero differential mismatches. |
| `RepeatedPolygonalFixedSource` / `repeated-polygonal-fixed-source` | `ContinuousShortestPathMap` via preprocess/query | `UseNow` | [Repeated polygonal fixed source](repeated-polygonal-fixed-source.md) | Prepared geometry kernel with direct-source incumbent; lower-bound terminal hierarchy; taut/reflex reduction with streamed graph construction | Establish Criterion build/query/batch authority, then ablate validate-once, direct-source visibility, scratch reuse, obstacle boxes, and edge indexing one mechanism at a time. |
| `ExactNavmeshRouting` / `exact-navmesh-routing` | `TRAStarBuilder` via `PreparedNavmeshBuilder` | `UseNow` | [Exact navmesh routing](exact-navmesh-routing.md) | Prepared portal-corner visibility graph; rooted portal-interval A*; TRA* incumbent plus exact proof search | Build the topological discriminator pack and independent portal-corner oracle first. Follow with an all-turn-node prepared visibility graph using exact Dijkstra before overlay A*, compact storage, or interval dominance. |
| `InterpolatedDynamicReplanning` / `interpolated-dynamic-replanning` | `FieldDStar` via `InterpolatedGridReplanner` | `Watch` | [Interpolated dynamic replanning](interpolated-dynamic-replanning.md) | Incremental edge-interpolation repair; certified adaptive boundary intervals; exact incremental current-semantics center graph | Freeze and label `CenterGraphV0`, `FieldStencilV1`, and `CellLengthWeightedV0`; add the crossed-cell iterator and a heap-based exact center-graph engine first. The genuine stencil engine follows against that migration oracle. |

The ordering in the final column is intentionally sometimes different from a
proposal's candidate rank. A correctness oracle, benchmark authority, or
migration-safe engine can be the first implementation dependency without being
the intended product winner.

## Cross-document execution order

### Phase 0: freeze claims and evidence

1. Freeze each lane's movement, cost, invalid-input, no-path, tie, and numeric
   contract. Do not use a solver name as a substitute for that contract.
2. Give every lane an independent correctness authority at the scale needed for
   candidate differential tests. Any-angle and navmesh require new discriminator
   oracles before their current labels can support exactness claims.
3. Refresh baselines on the same commit, machine, profile, pack, and schema used
   for candidates. The benchmark scorecard records coverage, not head-to-head
   comparability.
4. Add named diagnostics before algorithm changes, but keep instrumentation off
   the production hot path or prove its disabled overhead negligible.

### Phase 1: shared low-risk kernels

These foundations can proceed independently, but consumers should converge on
one implementation per semantic domain:

| Foundation | Primary owner | Downstream consumers | Boundary |
| --- | --- | --- | --- |
| Index-native cardinal-grid traversal and reusable dense workspaces | Weighted-grid first wave | Static A*, Dijkstra, dynamic replanning, center-graph replanning | Preserve checked-overflow and neighbor-order behavior per consumer; do not silently make public A* uniform-only. |
| Integer/open-set diagnostics and generation-aware scratch | Weighted and dynamic grid lanes | Static grid and replanning candidates | Share mechanisms, not one forced queue policy; settled cells, repaired vertices, and interval states remain different units. |
| Instrumented polygon visibility/segment kernel and conservative edge index | Exact polygonal scene | Fixed-source polygon map | Raw polygon boundary-contact semantics are the authority. Refactor before either lane independently grows a second geometry implementation. |
| Navmesh portal geometry and discriminator oracle | Exact navmesh routing | Portal-visibility and interval candidates | Keep separate from raw polygon visibility: portal crossings, cell coverage, duplicate portals, and endpoint membership have different legality rules. |
| Crossed-cell iterator and explicit interpolation cost model | Interpolated replanning | Center-graph, stencil, and certificate engines | Boundary ownership and partial/fallback policy must be versioned independently from full-path search. |
| Versioned benchmark metadata and comparison join | Benchmark harness | Every proposal | Extend the shared report schema with lane-specific counters; do not overload `visited_nodes` to compare unlike states. |

### Phase 2: highest-confidence exact contenders

Run narrow, independently revertible waves in this order where dependencies
permit:

1. weighted index-hotpath Dijkstra and static uniform A* hot-path ablations;
2. dynamic exact integer repair core and interpolated exact center-graph core;
3. polygon edge index, then lazy visibility A* and fixed-source direct-incumbent
   query;
4. any-angle corner oracle plus real row-interval search;
5. navmesh discriminator oracle plus prepared portal-corner graph.

Each step must recapture its baseline and candidate in one comparison wave. A
mechanism which misses its gate is removed without blocking the next independent
mechanism.

### Phase 3: prepared and workload-specialized contenders

- Static grids: separator landmarks only for repeated immutable-map queries.
- Weighted grids: reverse distance fields for repeated fixed-goal queries, then
  exact portal/separator hierarchies for many arbitrary queries.
- Polygon scenes: prepared tangent graph and lower-bound terminal hierarchy.
- Navmeshes: endpoint-overlay portal graph, then rooted portal intervals.
- Dynamic lanes: adaptive restart only after repair-damage features and
  crossover points are measured on held-out traces.

Prepared candidates must report build time, retained bytes, isolated warm query
time, and `build + Q queries`. A query-time win without a finite, relevant
break-even is a specialist result, not a default replacement.

### Phase 4: wild branches and portfolios

Only after the exact or certified authorities exist should the project fund
bit-parallel wavefronts, support-counted dynamic DAGs, continuous wavefront
events, visibility-region indexes, portal-window propagation, separator graphs,
bidirectional interval cones, or refracting wavefronts. Keep each in a separate
engine until its proof obligations and failure regimes are observable.

Automatic portfolios are last. Train deterministic thresholds on one seed or
scene split, freeze them, and report held-out regret. An exact portfolio must
route uncertainty to an exact fallback; a bounded mode needs a separate API and
an explicit bound-bearing result.

## Shared correctness rules

The repository's lane-specific policy in `docs/correctness-oracle-v0.md` remains
authoritative. Every candidate comparison should enforce all applicable rules:

1. Validate the public result contract before timing claims: exact endpoint
   identity, legal steps or segments, correct invalid-input category, explicit
   no-path, and a recomputed cost consistent with the returned witness.
2. Compare exact cost rather than exact path shape whenever multiple optimal
   witnesses exist. Freeze path shape only for an intentionally canonical
   Level-A fixture.
3. Use an independent oracle. A production segment predicate, interpolation
   kernel, or overflow rule cannot be its own sole validator. Exhaustive tiny
   cases, deterministic random differential cases, metamorphic cases, and named
   adversarial fixtures should precede scale timing.
4. Check every update prefix in replanning traces, including no-op, block,
   unblock, cost increase/decrease, disconnect/reconnect, oscillation, goal
   movement where supported, and long-lived queue aging.
5. A budget may select another complete exact solver; it may not turn incomplete
   search into `NoPath`. Approximate candidates must be additive surfaces with a
   declared and tested bound.
6. Treat floating-point "exact" as exact relative to the lane's documented
   `f64` predicates and tolerance. Heap ordering must remain a transitive total
   order; tolerances belong in stale, dominance, and final-certificate checks,
   not in `Ord`.
7. Preserve determinism under fixed inputs and seeds. Ambiguous geometry must
   retain candidates or fall back conservatively rather than prune optimistically.
8. Preserve a known-correct baseline as an oracle and fallback until promotion
   gates pass on held-out data.

## Shared benchmark and selection rules

1. Separate Micro, Corpus, and Stress evidence. Micro and Stress expose
   mechanisms and cliffs; neither alone promotes a default.
2. Freeze the scenario pack, correctness policy, artifact schema, command, and
   measurement procedure for a prove wave. Reset the comparison when any of
   those changes.
3. Run baseline and candidate with the same commit, process setup, compiler
   profile, machine/CPU policy, and randomized or balanced algorithm order.
   Record revision, dirty status, toolchain, target, CPU, candidate/config,
   pack/generator version, seed, and timing mode.
4. Use warmed Criterion distributions for authority claims. Keep one-shot
   `Instant` captures as directional evidence only. Retain raw estimates and
   confidence intervals; an interval crossing a gate is inconclusive.
5. Report per-family p50 and tail behavior plus an aggregate suited to the
   metric. Never average away a catastrophic family, an infinite prepared
   break-even, an invalid path, or a correctness mismatch.
6. Separate cold public calls, warm workspace reuse, prepared build/query,
   incremental update ingestion, repair, reconstruction, and end-to-end trace
   time. Do not combine them into one unlabeled speedup.
7. Report algorithm-specific work counters: relaxations, queue operations,
   stale pops, generated/expanded states, visibility or segment tests, repaired
   vertices, peak frontier, allocations, and retained/scratch bytes where
   relevant. Keep `visited_nodes` for API compatibility, but name its unit and
   do not compare unlike units directly.
8. Include thesis, anti-thesis, crossover, no-path, tiny/setup-dominated,
   repeated-query, and scale families. Split tunable corpora into training and
   holdout sets before selecting thresholds.
9. Prepared break-even is computed from measured build and query distributions,
   conservatively using the upper bound on extra build cost and lower bound on
   query savings. Report infinity when no break-even exists.
10. Promotion requires zero correctness regressions, a declared workload,
    reproducible held-out improvement, bounded memory, and an explicit fallback
    or specialist boundary. Update `SolverPortfolio`, README/quickstart,
    stability/catalog artifacts, and canonical reports together only after that
    decision.

## Review caveats and open proof obligations

- **Portfolio labels are ahead of proof in two exact-named lanes.** Current
  `Anya` delegates to Theta*, and current TRA* selects and refines one BFS cell
  corridor without proving global Euclidean optimality. `UseNow` does not close
  either gap. Avoid stronger exactness wording until the independent oracles and
  discriminator corpora land.
- **Two other names overstate implementation lineage.** `DStarLite` delegates
  to the start-rooted LPA* engine, while `FieldDStar` restarts an array-scanned
  center-graph search and implements no Field-D interpolation recurrence. The
  former may still return exact grid paths, but it is not independent benchmark
  evidence; the latter correctly remains `Watch` and needs explicit contract
  labels.
- **Coverage is not authority.** The scorecard's `covered` and `capture-only`
  states mean an artifact or capture surface exists. Several proposal baselines
  are single-shot, stale, uneven across competitors, or contain no timing at
  all. Old absolute timings from different waves must not be used as a
  head-to-head result.
- **Arithmetic semantics need one explicit decision for dynamic grids.** A* and
  Dijkstra use checked path accumulation and ignore overflowing multi-edge
  routes while accepting a single `usize::MAX` edge. The current LPA* stores
  labels as `f64` and reconstructs with saturating `usize` addition. Before an
  "exact integer" replanner is judged against restart A*, specify whether
  overflow means an unrepresentable route or a saturated route and make both
  oracle and public contract agree.
- **Floating geometry is not robust computational geometry.** Polygon,
  any-angle, navmesh, and interpolated proposals depend on epsilon-sensitive
  predicates. The documents use related but not identical absolute and
  scale-aware tolerances. Keep tolerances lane-local until a reviewed shared
  numeric policy exists, and add large-coordinate, near-collinear,
  boundary-touch, duplicate-portal, and pinch cases.
- **Shared predicates can create correlated false confidence.** The any-angle
  production line-of-sight check, polygon segment validator, navmesh path
  validator, and interpolation integrator need independent small oracles or
  deliberate fault-injection tests. Differential agreement between two engines
  sharing the same faulty predicate is insufficient.
- **Geometry-core ownership must be resolved before parallel implementation.**
  The one-shot polygon and fixed-source polygon plans both want node
  classification, visibility tests, edge indexes, caches, and reconstruction.
  Land one private raw-polygon core first. Do not reuse it for navmesh without a
  portal-aware adapter and separate legality tests.
- **State counters are not cross-algorithm metrics.** A popped grid cell, repaired
  vertex, row interval, visibility node, cell corridor, triangle, and portal
  interval are not comparable units. Runtime, memory, validity, and exact cost
  remain common; work counters require explicit names.
- **Prepared API lifetime and mutation semantics remain product decisions.**
  Every prepared candidate must define snapshot ownership, behavior after the
  source object changes, concurrency/workspace ownership, memory limits, and
  the query-count regime that amortizes build cost.
- **Dispatch can hide regressions.** A portfolio is acceptable only with frozen
  features and thresholds, held-out evaluation, total-work accounting for
  probes and fallbacks, and no silent replacement of a named algorithm with an
  unrelated solver.
- **The candidate gates are proposal-local.** Percentage thresholds differ by
  lane and are hypotheses, not project-wide guarantees. Apply the shared rules
  above first, then use each proposal's numeric gates as its explicit experiment
  acceptance criteria.

## Repository validation for an implementation wave

Run focused correctness and benchmark-capture checks named by the owning
proposal, then finish from the repository root with:

```sh
cargo fmt --all
cargo clippy --all-targets --all-features -- -D warnings
```

Canonical supporting policy:

- [Correctness and Oracle v0](../correctness-oracle-v0.md)
- [Benchmark Harness v0](../benchmark-harness-v0.md)
- [Benchmark Scorecard v0](../benchmark-scorecard-v0.md)
