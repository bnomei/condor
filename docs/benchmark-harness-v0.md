# Benchmark Harness v0

This document is the output artifact for `benchmark-harness-foundation/C001`.
It defines the first benchmark policy for `condor` so later algorithm
comparisons can be judged under one stable interpretation instead of ad hoc
timing runs.

## 1. Purpose

The benchmark lane exists to answer performance questions without weakening
correctness discipline.

`v0` should answer:

- which metrics are mandatory for every comparison
- which kinds of scenarios belong in the benchmark pack
- how a baseline is captured and compared
- when a benchmark question is still exploratory versus ready for a prove wave

This document depends on:

- `docs/map-corpus-v0.md` for map families and provenance rules
- `docs/correctness-oracle-v0.md` for the correctness constraints that all benchmarked algorithms must still satisfy

## 2. Benchmark Slices

Not every timed run should be treated the same way.
`v0` uses three benchmark slices.

### Slice A: Micro

Purpose:

- tiny, deterministic hot-path checks
- sanity checks for algorithm overhead and result-shape stability

Allowed source:

- tiny Tier 0 or tiny Tier 1 fixtures only

Use:

- exploratory timing
- smoke confirmation after changes

Not sufficient for:

- promotion claims by itself

### Slice B: Corpus

Purpose:

- the main comparison set for algorithm bake-offs

Allowed source:

- deterministic Tier 1 synthetic fixtures
- deterministic Tier 2 structured synthetic fixtures
- selective small Tier 4 adversarial shapes once the pack is frozen

Use:

- baseline capture
- candidate versus baseline comparison
- promotion decisions after the pack and schema are stable

### Slice C: Stress

Purpose:

- expose scalability issues, frontier blowups, or degenerate search behavior

Allowed source:

- large Tier 1, Tier 2, or Tier 4 scenarios

Use:

- exploratory evidence
- later prove waves

Not sufficient for:

- first-pass promotion claims without a corresponding Corpus result

## 3. Scenario-Pack Policy

The current repository has several canonical benchmark targets:

- `uniform`: synthetic uniform grid packs from `fixtures/benchmark_scenario_pack_v0.toml`
- `weighted`: synthetic weighted grid packs from `fixtures/weighted_benchmark_scenario_pack_v0.toml`
- `community-derived`: Condor-owned community-derived grid stress pack from `fixtures/community_benchmark_derived_scenario_pack_v0.toml`
- `continuous`: exact polygon-scene packs from `fixtures/polygon_scene_pack_v0.toml`
- `atlas`: external benchmark atlas grid subsets from `fixtures/atlas_scenario_pack_v0.toml`
- `navmesh`: dedicated exact navmesh benchmark packs from `fixtures/navmesh_benchmark_pack_v0.toml`

The benchmark/report pipeline is now widened to support these distinct pack
kinds while preserving comparable report metadata.

Prepared-query hierarchy work now has a dedicated atlas-backed capture path:

- `examples/capture_hierarchical_report.rs` records preprocessing cost, query
  cost, and suboptimality versus an exact `AStar` baseline for larger atlas
  scenarios

Rules for a scenario to enter the canonical pack:

- it must be reproducible from tracked metadata
- it must already satisfy the current correctness policy
- it must belong to one declared corpus family
- it must have a clear benchmark reason, not just exist because it is available

## 4. Mandatory Metrics

The current codebase can reliably report these core metrics now:

- `algorithm`
- `scenario_id`
- `family`
- `dimensions`
- `movement_model`
- `cost_model`
- `result_found`
- `path_cost`
- `visited_nodes`
- `runtime_estimate`

These should be considered mandatory in `v0`.

Prepared-query algorithms may additionally report:

- preprocessing runtime
- query runtime
- suboptimality against an exact baseline

Deferred metrics:

- allocations
- memory footprint
- cache behavior
- branch or SIMD counters

Those are useful later, but they should not be mandatory before the report
format and scenario pack are stable.

## 5. Artifact Schema

Every canonical benchmark capture should eventually record:

- run metadata:
  - toolchain
  - benchmark command
  - benchmark pack id
  - timestamp
- scenario metadata:
  - `scenario_id`
  - `family`
  - `dimensions`
  - `movement_model`
  - `cost_model`
- search metadata:
  - `algorithm`
  - `result_found`
  - `path_cost`
  - `visited_nodes`
- timing metadata:
  - `runtime_estimate`
  - any confidence or range output that Criterion makes available

The artifact may be stored as JSON, Markdown, or both, but the field set above
should remain stable across candidates in one comparison wave.

Interpolated replanning capture now also has canonical partial-path foundation
coverage:

- `examples/capture_replan_report.rs -- partial-path-foundation` emits
  `artifacts/benchmark-reports/partial-path-foundation-interpolated-partial-path-replan-trace-pack-v0-alpha.json`
- `examples/capture_replan_report.rs -- field-d-star-partial-path` emits
  `artifacts/benchmark-reports/field-d-star-partial-path-interpolated-partial-path-replan-trace-pack-v0-alpha.json`

Fallback return-surface work remains deferred; the current artifact only covers
the narrower partial-path foundation packet plus its first direct descendant.

## 6. Baseline-Capture Procedure

For `v0`, the baseline-capture procedure is:

1. `cargo check --benches`
2. run the lane that owns the frozen corpus (for example,
   `just bench-grid-core`)
3. record the benchmark target name and the stable scenario metadata
4. record the mandatory metrics under one artifact schema
5. do not compare candidate numbers against a baseline captured on a different scenario pack definition

Rules:

- if the scenario pack changes, the baseline resets
- if the correctness policy changes, the benchmark wave resets
- if the artifact schema changes, the comparison wave resets

## 7. Prove-Wave Entry Criteria

A question should graduate from explore into prove only when:

- the corpus pack for that wave is frozen
- the correctness policy for that wave is frozen
- the artifact schema is frozen
- the command and measurement procedure are frozen
- the candidate and baseline are run against the same scenario pack

Until then, benchmark work remains exploratory and should avoid hard
performance claims.

## 8. Current v0-alpha Position

Right now the repo has:

- a corpus baseline in `docs/map-corpus-v0.md`
- a correctness baseline in `docs/correctness-oracle-v0.md`
- isolated Criterion targets for grid, continuous, navmesh, and any-angle
  evidence lanes

That is enough to freeze the benchmark policy, but not enough to declare a
prove-ready canonical scenario pack yet.

Current bootstrap measurement:

- command: `just bench-grid-core`
- target: `bfs/128x128-gap-wall`
- observed time range: `[407.69 us, 409.53 us, 411.78 us]`
- outliers: `9 / 100` measurements high

This is useful as a bootstrap capture, but it should not be treated as the
full canonical pack on its own.

The dynamic replanning lane now uses one trace schema for both `LPA*` and
`D* Lite`, so descendant comparisons can stay on the same cold-start versus
repair artifact shape without widening the current replanning contract yet.

The fixed-goal interpolated replanning lane now uses one trace schema for
both the foundation packet and `FieldDStar`, so descendant comparisons stay
on the same deterministic update traces without widening the current
interpolated contract again.

The mutable-goal interpolated lane now uses one deterministic trace schema
for both the foundation packet and moving-goal `FieldDStar`, so descendant
comparisons stay on the same explicit goal-update traces without widening the
interpolated contract again.

The any-angle lane now uses one benchmark-pack and report schema for
`ThetaStar`, `LazyThetaStar`, and `Anya`, so descendant comparisons stay on
the same deterministic scenarios without widening the any-angle contract.
That benchmark scorecard records coverage and timing; it is **not** proof of
global Euclidean optimality. The independent correctness authority is the
crate-private corner-visibility oracle (`AnyAngleVisibilityGraphOracle`) and
dedicated corpus `fixtures/any_angle_correctness_pack_v0.toml`. Oracle
`search_with_diagnostics` exposes build/query counters (boundary edges, retained
corners, visibility checks, graph size, settled nodes, frontier peak) for
offline capture and future benchmark wiring. Production `Anya` still delegates
to `ThetaStar` until a real row-interval solver lands.
Mutable-start policy and broader pragmatic-navmesh rebundling remain deferred.

The interpolated replanning lane now also has one dedicated fallback trace
schema and report surface for the foundation packet:
`examples/capture_replan_report.rs -- fallback-foundation` emits
`artifacts/benchmark-reports/fallback-foundation-interpolated-fallback-replan-trace-pack-v0-alpha.json`.
Current interpolated artifact coverage is now:
- fixed-goal foundation plus `FieldDStar`
- moving-goal foundation plus moving-goal `FieldDStar`
- partial-path foundation plus partial-path `FieldDStar`
- fallback foundation plus fallback `FieldDStar`

For a public transparency surface over all of those artifacts (plus the ones
listed for the solver portfolio catalog and interpolated capture catalog), see
[`docs/benchmark-scorecard-v0.md`](docs/benchmark-scorecard-v0.md). Run
`cargo run -p condor-bench --example capture_benchmark_scorecard` to write the same table to
`artifacts/catalogs/benchmark-scorecard-v0.json`.

## 9. Spec Candidates

This loop now has two clean spec candidates:

- `scenario-pack-manifest-v0`: implement the first canonical benchmark scenario-pack manifest
- `benchmark-report-schema-v0`: implement the first stable result artifact format for captured benchmark runs

## 10. Decision Summary

Keep:

- three benchmark slices: Micro, Corpus, and Stress
- a mandatory core metric set centered on runtime, path cost, found/not-found, and visited nodes
- reset rules whenever corpus, correctness, or artifact schema changes
- the existing `bfs/128x128-gap-wall` target as a bootstrap benchmark, not the final canonical pack

Reject for now:

- adding more low-level metrics before the report format is stable
- treating one benchmark target as the whole scenario pack
- making promotion claims before the first canonical pack is frozen
