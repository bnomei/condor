# Phase 0 architecture contract (0.3.0 -> 0.4.0)

This file freezes the migration contract and tracks milestone progress across the migration.

## Baseline snapshot (current state)

- Package: `condor-pathfinding` (library name `condor`)
- Edition: `2024`
- Resolver mode today: non-virtual workspace (`resolver = "3"`) with root package + `tools/condor-lab`
- Public root modules in `src/lib.rs`: 35 (`condor_lab` moved to tooling member)
- Explicit integration-test targets in `Cargo.toml`: `grid_core`, `any_angle`, `grid_preprocessing`, `continuous`, `navmesh`, `replanning`, `benchmark_metadata`, `product_surface`, `story`, `mapf`
- Experimental stubs now live in private workspace crate `experiments/condor-experiments`

## Future package set (0.4.0 target)

Published:

1. `condor-pathfinding` (facade; library `condor`)
2. `condor-pathfinding-core`
3. `condor-pathfinding-grid`
4. `condor-pathfinding-geometry`
5. `condor-pathfinding-navmesh`

Private workspace members (`publish = false`):

1. `dev/condor-harness`
2. `dev/condor-bench`
3. `tools/condor-lab`
4. `experiments/condor-experiments`

## Public-item ownership map (single destination owner per extracted item)

A current module may be split only where this table explicitly says so; no extracted item may be duplicated between destination crates.

| Current `src/lib.rs` module | Future owner | Contract note |
| --- | --- | --- |
| `algorithms` | facade compatibility module | Keeps supported paths like `condor::algorithms::astar::AStar` via re-export shims |
| `any_angle` | `condor-pathfinding-grid` | Grid any-angle lane |
| `any_angle_benchmark_report` | `dev/condor-bench` | Benchmark evidence/reporting only |
| `atlas` | `dev/condor-bench` | Benchmark/governance catalog |
| `benchmark_capture` | `dev/condor-bench` | Benchmark capture ingestion |
| `benchmark_progress_tracker` | `dev/condor-bench` | Benchmark progress/reporting |
| `benchmark_scenario_pack` | `dev/condor-bench` | Scenario corpus for benchmark workflows |
| `benchmark_scorecard` | `dev/condor-bench` | Benchmark scorecards |
| `community_benchmark_atlas` | `dev/condor-bench` | Community benchmark cataloging |
| `condor_lab` | `tools/condor-lab` | TUI/tooling only |
| `consumer_surface_index` | facade | Curated discovery surface |
| `continuous` | `condor-pathfinding-geometry` | Polygonal/continuous lane contracts |
| `error` | split: owning domain crates + `condor-harness` | Runtime errors stay with their domain; artifact/load errors move to harness. The facade must not re-export harness errors. |
| `flow_field` | `condor-pathfinding-grid` | Grid lane functionality |
| `grid` | `condor-pathfinding-grid` | Grid domain core |
| `grid_generators` | `condor-pathfinding-grid` | Generator utilities remain in grid crate unless later proven test-only |
| `hierarchical` | `condor-pathfinding-grid` | Preprocessed/hierarchical grid lane |
| `mapf` | `condor-pathfinding-grid` | MAPF foundation remains in grid domain |
| `navmesh` | `condor-pathfinding-navmesh` | Navmesh lane core |
| `path` | `condor-pathfinding-grid` | Concrete grid paths remain grid-owned |
| `point` | `condor-pathfinding-grid` | Integer grid-cell coordinates remain grid-owned |
| `polyanya` | `condor-pathfinding-navmesh` | Optional navmesh sub-surface |
| `polygonal` | split: `condor-pathfinding-geometry` + `condor-pathfinding-core` | Polygon substrate stays in geometry; neutral `Point2` moves to core |
| `prepared_any_angle` | `condor-pathfinding-grid` | Prepared any-angle grid lane |
| `preprocessed_grid` | `condor-pathfinding-grid` | Grid preprocessing lane |
| `public_surface_audit` | archive/remove from runtime | Governance inventory becomes generated docs or a private tooling artifact |
| `release_readiness` | archive/remove from runtime | Governance artifact; not runtime API |
| `replanning` | `condor-pathfinding-grid` | Dynamic/interpolated replanning lane |
| `replanning_capture_catalog` | `dev/condor-bench` | Capture cataloging is bench/harness concern |
| `search` | split: `condor-pathfinding-grid` + `condor-pathfinding-core` | Grid request/trait/error/stats/result aliases remain grid-owned; only generic outcome/status primitives move to core |
| `shortest_path_map` | `condor-pathfinding-geometry` | Repeated polygonal fixed-source lane |
| `solver_portfolio` | facade | Canonical recommendation surface |
| `stability_matrix` | archive/remove from runtime | Readiness/support claims are generated from promotion evidence, not shipped as runtime metadata |
| `story_family_catalog` | `dev/condor-bench` | Story/benchmark cataloging |
| `topological_fracture_search` | `condor-pathfinding-geometry` | Geometry lane algorithm |
| `visibility_graph` | `condor-pathfinding-geometry` | Geometry lane algorithm |

## Public loader and catalog API classification

| Current public function | 0.4.0 disposition | Reason |
| --- | --- | --- |
| `load_polygon_scene_pack` | keep public runtime (geometry) only after redesign | It must decode consumer-supplied input and must not embed repository fixture packs; embedded starter/stress corpora move to harness/bench |
| `load_polygon_scene_stress_pack` | move to harness/bench | Stress corpus, not normal runtime input |
| `load_dynamic_navmesh_update_trace_pack` | move to harness/bench | Trace-pack replay/evidence surface |
| `load_flow_field_story_pack` | move to harness/bench | Story corpus loading |
| `load_mapf_fixture_pack` | move to harness | Fixture-pack loading |
| `load_replan_story_pack` | move to harness/bench | Story/capture corpus loading |

`query_interpolated_grid` remains runtime API in grid domain.

## Feature contract for facade

Planned facade features (additive, coarse):

- `default = ["full"]`
- `full = ["grid", "polygonal", "navmesh", "polyanya"]`
- `grid = ["dep:condor-pathfinding-grid"]`
- `polygonal = ["dep:condor-pathfinding-geometry"]`
- `navmesh = ["polygonal", "dep:condor-pathfinding-navmesh"]`
- `polyanya = ["navmesh", "condor-pathfinding-navmesh/polyanya"]`

No benchmark/harness/lab/story/readiness/experiments features on published runtime crates.

## Naming and ownership status

- Root package name and ownership are already established (`condor-pathfinding`).
- New implementation package names are provisional until crates.io availability and ownership are confirmed.
- Direct crates.io API ownership availability checks from this environment are blocked by crates.io data-access policy responses (`HTTP 403`).
- Phase 0 does not pass, and no extraction begins, until that confirmation freezes the final package names.

## Milestone status

- Phase 0 architecture contract draft: complete (this file + ADR-0001).
- Phase 1 initial slice: complete for `tools/condor-lab` extraction (workspace member created, root TUI deps removed, lab binary moved).
- Phase 1 benchmark lane extraction: complete for `dev/condor-bench` Criterion bench ownership (bench manifests/files moved and Justfile bench lanes retargeted).
- Phase 1 experiments extraction: complete for `experiments/condor-experiments` lane stubs (stub modules moved out of `src/algorithms`).
- Remaining Phase 1 work continues in later slices (benchmark/reporting runtime module ownership split).
