# Compare pathfinding performance

[All guides](README.md) · [Browse results in Condor Lab](labs.md#browse-the-catalog-in-condor-lab) · [Contributor checks](../CONTRIBUTING.md#validation)

Choose a workload that matches your game. A solver that pays for an index
once per level can lose if you rebuild it every frame. Compare complete
sessions, including setup, edits and fallback, before comparing individual
queries. Check ordered steps as well as cost if your game depends on ties.

## Condor and `pathfinding` on one game map

This historical comparison uses 910 four-way routes on the 281×209 *Dragon Age*
`arena2` map from the [Moving AI benchmarks](https://movingai.com/benchmarks/grids.html).
Each time is the median of three runs on one Xeon core (Linux x86-64, optimized
Rust 1.100.1), excluding map setup. The ratios apply to these versions and this map.

| Algorithm | [`pathfinding`](https://crates.io/crates/pathfinding) 4.18.0 | Condor 0.7.0 | Speedup |
| --- | ---: | ---: | ---: |
| BFS | 424 ms | 52 ms | 8.2× |
| Bidirectional BFS | 292 ms | 44 ms | 6.6× |
| A* | 441 ms | 129 ms | 3.4× |
| Dijkstra, terrain costs 1 to 4 | 862 ms | 378 ms | 2.3× |

Condor's grid solvers can index tiles directly. `pathfinding` accepts
arbitrary graph nodes. The comparison in `competitors.rs` gives it padded
cell indices and allocation-free neighbor iteration. Both
crates return full paths. The benchmark checks every route cost for equality
before timing. Run `just bench-competitors` to compare the current checkout.

## Run one benchmark

Use Rust, Cargo and `just` from the repository root. The
[benchmark binaries](https://github.com/bnomei/condor/tree/main/dev/condor-bench/benches)
require a full checkout. To compile without
measuring, run `just bench-compile-one grid_core` or substitute another
binary below. CI uses `just bench-compile-all`. For measurements, pick one
[recipe](../Justfile) and look for Criterion's time estimates.

| Workload | Binary | Command |
| --- | --- | --- |
| Basic grid solvers | `grid_core` | `just bench-grid-core uniform` (or `weighted`, `community`, `atlas`) |
| Multi-query grid scenarios | `grid_lab` | `just bench-grid-lab story-grid` or `just bench-grid-lab story-weighted` |
| Editor sessions and route choices | `grid_lab` | `just bench-grid-lab specialists` |
| Polygonal scenes | `continuous_core` | `just bench-continuous-core` |
| Polygonal stress cases | `continuous_stress` | `just bench-continuous-stress` |
| Direct navmesh queries | `navmesh_direct` | `just bench-navmesh-direct` |
| Prepared navmesh queries | `navmesh_prepared` | `just bench-navmesh-prepared` |
| Any-angle grid searches | `any_angle` | `just bench-any-angle` |
| Any-angle promotion cases | `any_angle_promotion` | `just bench-any-angle-promotion` |
| Other Rust implementations | `competitors` | `just bench-competitors` |

### Read the editor comparisons

Use `just bench-grid-lab specialists -- --test` to check the
comparisons in `grid_lab/specialists.rs` without
timing. `session` includes preparation. `reuse` starts with prepared data.
Different workloads check different answers:

| Case | What to compare |
| --- | --- |
| Yen | One, two and three ranked routes against the cost of one Dijkstra route. |
| Door Pairs | A full report against repeated Edit Band previews. A separate case rejects the request and retries it. |
| Door Atlas and Edit Band | Fresh A* searches on edited copies. [Tie guarantees differ](edits.md#preview-one-trip-in-a-game-editor). |
| `terrain-skeleton` | Full ordered walks in a two-trip session, a reused view and fresh A*. Try short and long detours with and without scattered tolls. |
| Route Pins and Toll Windows | Rebuild the constrained trip for each choice, or check A* from every open start for a toll change. |
| `depot` and `repairs` | Match seven A* walks. Load Split can change the walks but must preserve prices. Compare repairs with rebuilding the field and fresh searches. |
| `door-visits` | Fresh and cached capped A*, including searches when a quote is unavailable. Time rank selection separately because A* doesn't expose expansion order. |
| `shortcut-waypoints` | Check retained indices, points and length against every ordered deletion on tiny routes. The greedy route and invalid leg are untimed controls. |
| `reroute` | Compare every legal joint schedule on tiny boards. Extending the deadline from tick 3 to 5 saves one of three orders. The starter can change extra names. |
| `exact-fares` | Check nine counts against an A* minimum and one search per price. Only 2 and 10 work on the ring. Revisiting the start would wrongly allow 4. |
| `clearance` | Compare with breadth-first search over legal corner edits. Checking only the old and new walks misses ticket 40, which blocks every chain. |
| `backup-routes/capped` | Check all affordable pairs of simple walks on tiny maps. At least one card must work after each listed door closes on its own. |

## Capture reports

Run the benchmark for a pack and solver first. `capture_benchmark_report`
reads existing Criterion estimates. For example, after `just bench-grid-core uniform`, run:

```sh
cargo run -p condor-bench --example capture_benchmark_report -- uniform bfs
```

Replace `uniform bfs` with a matching pair such as `community-derived astar`,
`atlas astar` or `navmesh polyanya`. Other pack names include `weighted`,
`story-grid-lab`, `story-weighted-lab`, `continuous`, `continuous-stress`,
`any-angle`, `any-angle-v1` and `any-angle-v2`. The generated `any-angle-v1`
pack measures only Anya. For `atlas`, use `bfs` or `astar` here and the
separate `capture_hierarchical_report` example for HPA*.

If estimates are missing, the error gives a rerun command for that pack.
For a complete `story-grid-lab` report, include the open-field stress cases
with `CONDOR_STORY_STRESS=1 just bench-grid-lab story-grid`. Keep generated
reports under `target/condor/` locally. They are not inputs to the library
or published data.

For the following reports, run `cargo run -p condor-bench --example NAME`
with the appropriate program from [the capture tools](https://github.com/bnomei/condor/tree/main/dev/condor-bench/examples).

| Program | What to inspect |
| --- | --- |
| `capture_preprocessed_grid_report` | `reports/static-prepared-grid-foundation-v0.json` separates the pass-through snapshot, HPA* and subgoal graph. |
| `capture_continuous_shortest_path_map_report` | Fixed-source preprocessing and repeated polygonal queries. These aren't Criterion timings. |
| `capture_dynamic_navmesh_report` | Availability updates, invalidation, raw queries and rebuilt results. |
| `capture_mapf_report` | `mapf-conformance.toml` separates validation from starter planning. Check conflicts, makespan and sum of costs. A failed fixed-order plan doesn't prove impossibility. |
| `capture_benchmark_scorecard` | `catalogs/benchmark-scorecard-v0.json` shows report coverage. |
| `capture_benchmark_progress_tracker` | `catalogs/benchmark-progress-tracker-v0.json` lists gaps and evidence by stable `row_id`. |
| `capture_stability_matrix` | `catalogs/stability-matrix-v0.json` separates stable defaults, watch-only APIs and supporting tools. |
| `capture_release_readiness` | `catalogs/release-readiness-v0.json` records the [release checklist](../CONTRIBUTING.md#validation). It doesn't publish anything. |

## Distinguish measured and synthetic data

The story catalog (`StoryFamilyCatalog`) records
what each scenario tests, its comparison solver, provenance and failure
conditions. S0 defines the catalog, S1 covers 120 multi-query grid scenarios,
S2 adds weighted and any-angle maps, and S3 stresses polygonal routing.
Use `just test-story` to check them and `cargo run -p condor-bench --example capture_story_family_catalog`
to export the catalog. **`seed_story_reports` uses synthetic timing estimates**
to test report generation. Only path costs and expansion counts come from
live searches. Don't cite seeded reports as performance measurements.

The community atlas contains Condor scenarios inspired by Moving AI and
Iron Harvest. They don't reproduce the official suites. Inspect
`CommunityBenchmarkAtlas::families()` and `scenario_index()`, or run:

```sh
cargo run -p condor-bench --example capture_community_benchmark_atlas
cargo run -p condor-bench --example inspect_astar_rooms -- community-derived mai-rts-frontier-96x64
```

In the [benchmark source](https://github.com/bnomei/condor/tree/main/dev/condor-bench/src),
see `ConsumerSurfaceIndex` for entry points, `InterpolatedReplanningCaptureCatalog`
for replanning traces and `PublicSurfaceAudit` for the public API baseline.
