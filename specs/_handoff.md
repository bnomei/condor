# Program handoff

Last updated: 2026-03-15T11:55:42Z

## Current focus
- `grand-plan-integration/C001` is now closed, and its emitted post-adapter
  program wave is implemented and validated on `main`:
  `navmesh-exact-mesh-adapter-v0`,
  `benchmark-atlas-foundation-v0`,
  `grid-reachability-island-index-v0`,
  `any-angle-grid-foundation-v0`,
  `practical-navmesh-foundation-v0`,
  `dynamic-replanning-foundation-v0`, and
  `hierarchical-grid-foundation-v0`. The next control-plane step is to reopen
  `grand-plan-integration` for `C002` so the repo can rerank the next bounded
  wave from the updated baseline.
- `pathfinding-algorithm-bakeoff/C079` emitted the reusable exact navmesh
  adapter checkpoint, and that checkpoint plus the post-adapter roadmap wave
  are now landed on `main`. The next exploratory step is a fresh selection
  cycle rather than replaying the old emitted queue.
- Execution mode: adaptive (cap: 1, bundle depth: 1)

## Reservations
- (none)

## In progress tasks
- (none)

## Pending verification
- `scenario-pack-manifest-v0/T001`: mayor verification passed
  - Covers: R001, R002, R003, R005, R006
- `scenario-pack-manifest-v0/T002`: mayor verification passed
  - Covers: R003, R004, R005, R006
- `benchmark-report-schema-v0/T001`: mayor verification passed
  - Covers: R001, R003, R005, R006
- `benchmark-report-schema-v0/T002`: mayor verification passed
  - Covers: R001, R002, R004, R005, R006, R007
- `astar-v0/T001`: mayor verification passed
  - Covers: R001, R002, R003, R004
- `astar-v0/T002`: mayor verification passed
  - Covers: R001, R005
- `algorithm-comparison-benchmark-v0/T001`: mayor verification passed
  - Covers: R001, R002, R004
- `algorithm-comparison-benchmark-v0/T002`: mayor verification passed
  - Covers: R002, R003, R004, R005
- `bidirectional-bfs-v0/T001`: mayor verification passed
  - Covers: R001, R002, R003, R004, R005
- `bidirectional-bfs-v0/T002`: mayor verification passed
  - Covers: R001, R002, R004, R007
- `bidirectional-bfs-v0/T003`: mayor verification passed
  - Covers: R006, R007
- `path-validation-helpers-v0/T001`: mayor verification passed
  - Covers: R001, R002, R003, R004
- `path-validation-helpers-v0/T002`: mayor verification passed
  - Covers: R005
- `rectangular-symmetry-reduction-v0/T001`: mayor verification passed
  - Covers: R001, R002, R003, R004, R005, R006
- `rectangular-symmetry-reduction-v0/T002`: mayor verification passed
  - Covers: R001, R004, R007
- `rectangular-symmetry-reduction-v0/T003`: mayor verification passed
  - Covers: R008
- `jump-point-search-cardinal-pruning-v0/T001`: mayor verification passed
  - Covers: R001, R002, R003, R004, R005
- `jump-point-search-cardinal-pruning-v0/T002`: mayor verification passed
  - Covers: R001, R003, R004, R007
- `jump-point-search-cardinal-pruning-v0/T003`: mayor verification passed
  - Covers: R006, R007
- `benchmark-capture-reliability-v0/T001`: mayor verification passed
  - Covers: R001, R004, R005
- `benchmark-capture-reliability-v0/T002`: mayor verification passed
  - Covers: R002, R003, R006
- `rectangular-symmetry-reduction-materialization-v0/T001`: mayor verification passed
  - Covers: R001, R002, R003, R004, R005
- `rectangular-symmetry-reduction-materialization-v0/T002`: mayor verification passed
  - Covers: R003, R004, R005, R006
- `rectangular-symmetry-reduction-materialization-v0/T003`: mayor verification passed
  - Covers: R006, R007
- `weighted-grid-and-dijkstra-v0/T001`: mayor verification passed
  - Covers: R001, R002, R003
- `weighted-grid-and-dijkstra-v0/T002`: mayor verification passed
  - Covers: R004, R005
- `weighted-grid-and-dijkstra-v0/T003`: mayor verification passed
  - Covers: R006, R007, R008
- `weighted-benchmark-pack-v0/T001`: mayor verification passed
  - Covers: R001, R002, R003
- `weighted-benchmark-pack-v0/T002`: mayor verification passed
  - Covers: R004, R005, R006, R008
- `weighted-benchmark-pack-v0/T003`: mayor verification passed
  - Covers: R005, R007
- `weighted-astar-v0/T001`: mayor verification passed
  - Covers: R001, R002, R003
- `weighted-astar-v0/T002`: mayor verification passed
  - Covers: R004
- `weighted-astar-v0/T003`: mayor verification passed
  - Covers: R005, R006
- `weighted-benchmark-pack-expansion-v0/T001`: mayor verification passed
  - Covers: R001, R002, R003
- `weighted-benchmark-pack-expansion-v0/T002`: mayor verification passed
  - Covers: R003, R004
- `weighted-benchmark-pack-expansion-v0/T003`: mayor verification passed
  - Covers: R005, R006, R007
- `weighted-astar-guidance-v0/T001`: mayor verification passed
  - Covers: R001, R002, R005
- `weighted-astar-guidance-v0/T002`: mayor verification passed
  - Covers: R001, R003, R005
- `weighted-astar-guidance-v0/T003`: mayor verification passed
  - Covers: R003, R004, R005
- `weighted-astar-slack-churn-diagnostics-v0/T001`: mayor verification passed
  - Covers: R001, R002, R005
- `weighted-astar-slack-churn-diagnostics-v0/T002`: mayor verification passed
  - Covers: R002, R003, R004
- `weighted-astar-goal-bound-pruning-v0/T001`: mayor verification passed
  - Covers: R001, R002, R005
- `weighted-astar-goal-bound-pruning-v0/T002`: mayor verification passed
  - Covers: R002, R003, R004
- `weighted-astar-goal-bound-pruning-v0/T003`: mayor verification passed
  - Covers: R003, R004, R005
- `weighted-astar-post-goal-ordering-diagnostics-v0/T001`: mayor verification passed
  - Covers: R001, R002, R005
- `weighted-astar-post-goal-ordering-diagnostics-v0/T002`: mayor verification passed
  - Covers: R003, R004, R005
- `weighted-astar-post-goal-regrowth-diagnostics-v0/T001`: mayor verification passed
  - Covers: R001, R005
- `weighted-astar-post-goal-regrowth-diagnostics-v0/T002`: mayor verification passed
  - Covers: R002, R003, R004, R005
- `weighted-astar-post-goal-regrowth-composition-diagnostics-v0/T001`: mayor verification passed
  - Covers: R001, R005
- `weighted-astar-post-goal-regrowth-composition-diagnostics-v0/T002`: mayor verification passed
  - Covers: R002, R003, R004, R005
- `weighted-astar-first-touch-regrowth-slack-diagnostics-v0/T001`: mayor verification passed
  - Covers: R001, R005
- `weighted-astar-first-touch-regrowth-slack-diagnostics-v0/T002`: mayor verification passed
  - Covers: R002, R003, R004, R005
- `uniform-benchmark-correctness-fixture-pack-v0/T001`: mayor verification passed
  - Covers: R002, R004, R005
- `uniform-benchmark-correctness-fixture-pack-v0/T002`: mayor verification passed
  - Covers: R001, R002, R003, R004
- `weighted-correctness-fixture-pack-v0/T001`: mayor verification passed
  - Covers: R002, R004, R005
- `weighted-correctness-fixture-pack-v0/T002`: mayor verification passed
  - Covers: R001, R002, R003, R004
- `benchmark-portfolio-summary-v0/T001`: mayor verification passed
  - Covers: R001, R002, R003, R004, R005
- `benchmark-portfolio-summary-v0/T002`: mayor verification passed
  - Covers: R006
- `benchmark-candidate-wave-reporting-v0/T001`: mayor verification passed
  - Covers: R001, R002, R003, R004, R005
- `benchmark-candidate-wave-reporting-v0/T002`: mayor verification passed
  - Covers: R003, R004, R005
- `benchmark-candidate-wave-reporting-v0/T003`: mayor verification passed
  - Covers: R006
- `continuous-polygonal-foundation-v0/T001`: mayor verification passed
  - Covers: R001, R002, R003, R003A, R007
- `continuous-polygonal-foundation-v0/T002`: mayor verification passed
  - Covers: R002, R003, R004, R005A, R007
- `continuous-polygonal-foundation-v0/T003`: mayor verification passed
  - Covers: R004, R005, R005A, R006, R007
- `topological-fracture-search-v0/T001`: mayor verification passed
  - Covers: R002, R003, R004, R007
- `topological-fracture-search-v0/T002`: mayor verification passed
  - Covers: R001, R003, R004, R005
- `continuous-algorithm-comparison-benchmark-v0/T001`: mayor verification passed
  - Covers: R001, R002, R004
- `continuous-algorithm-comparison-benchmark-v0/T002`: mayor verification passed
  - Covers: R001, R002, R005
- `continuous-algorithm-comparison-benchmark-v0/T003`: mayor verification passed
  - Covers: R003, R005
- `navmesh-foundation-v0/T001`: mayor verification passed
  - Covers: R001, R002, R003, R004, R006
- `navmesh-foundation-v0/T002`: mayor verification passed
  - Covers: R002, R003, R005, R006
- `navmesh-foundation-v0/T003`: mayor verification passed
  - Covers: R003, R004, R005
- `navmesh-exact-search-contract-v0/T001`: mayor verification passed
  - Covers: R001, R002, R006
- `navmesh-exact-search-contract-v0/T002`: mayor verification passed
  - Covers: R003, R004, R006
- `navmesh-exact-search-contract-v0/T003`: mayor verification passed
  - Covers: R004, R005
- `polyanya-v0/T001`: mayor verification passed
  - Covers: R001, R002, R006
- `polyanya-v0/T002`: mayor verification passed
  - Covers: R002, R003, R004, R006
- `polyanya-v0/T003`: mayor verification passed
  - Covers: R003, R004, R005

## Blockers
- (none)

## Next ready tasks
- (none; reopen `grand-plan-integration` for `C002` to emit the next bounded
  wave now that the post-adapter program is landed)

## Notes
- `docs/grand-plan-v0.md` is the completed post-adapter roadmap note and
  should be treated as the historical basis for the now-landed seven-packet
  wave plus the explicit defers of the visual lab and MAPF categories.
- `specs/navmesh-exact-mesh-adapter-v0/` is implemented and validated through
  `src/navmesh/adapter.rs`, `tests/navmesh_exact_mesh_adapter_v0.rs`, and the
  shared adapter reuse in `src/polyanya.rs`.
- `specs/benchmark-atlas-foundation-v0/` is implemented and validated through
  `src/atlas.rs`, the atlas-backed fixture manifests under `fixtures/atlas/`,
  the widened benchmark/report pipeline in `benches/baseline.rs` plus
  `examples/capture_benchmark_report.rs`, and the canonical atlas/navmesh
  artifacts under `artifacts/benchmark-reports/`.
- `specs/grid-reachability-island-index-v0/` is implemented and validated
  through `src/grid/reachability.rs`, the shared pathfinder integrations on the
  current 4-way lane, and `tests/grid_reachability_v0.rs`.
- `specs/any-angle-grid-foundation-v0/` is implemented and validated through
  `src/any_angle.rs`, `src/algorithms/theta_star.rs`, the distinct any-angle
  benchmark pack under `fixtures/any_angle_benchmark_pack_v0.toml`, and the
  canonical `theta-star` artifact under `artifacts/benchmark-reports/`.
- `specs/practical-navmesh-foundation-v0/` is implemented and validated
  through the shared corridor/funnel substrate in `src/navmesh/`,
  `tests/practical_navmesh_v0.rs`, and the reused `Polyanya` tautening path.
- `specs/dynamic-replanning-foundation-v0/` is implemented and validated
  through `src/replanning.rs`,
  `src/algorithms/lifelong_planning_astar.rs`,
  `fixtures/replan_trace_pack_v0.toml`,
  `examples/capture_replan_report.rs`, and the canonical replanning artifact
  under `artifacts/benchmark-reports/`.
- `specs/hierarchical-grid-foundation-v0/` is implemented and validated
  through `src/hierarchical.rs`, `src/algorithms/hpastar.rs`,
  `examples/capture_hierarchical_report.rs`,
  `tests/hierarchical_benchmark_capture_v0.rs`, and the atlas-backed
  `hpa-star` artifact under `artifacts/benchmark-reports/`.
- `correctness-fixture-pack-v0` was emitted from `correctness-oracle-matrix/C001`.
- `correctness-fixture-pack-v0` is implemented and validated through `tests/correctness_fixture_pack_v0.rs`.
- `scenario-pack-manifest-v0` is implemented and validated through `fixtures/benchmark_scenario_pack_v0.toml` and the manifest-backed `benches/baseline.rs`.
- `benchmark-report-schema-v0` is implemented and validated through `src/benchmark_scenario_pack.rs`, `examples/capture_benchmark_report.rs`, and `artifacts/benchmark-reports/bfs-scenario-pack-v0-alpha.json`.
- `astar-v0` is implemented and validated through `src/algorithms/astar.rs` plus the shared correctness fixture pack in `tests/correctness_fixture_pack_v0.rs`.
- `algorithm-comparison-benchmark-v0` is implemented and validated through the multi-algorithm `benches/baseline.rs`, the parameterized `examples/capture_benchmark_report.rs`, and the paired BFS/A* report artifacts in `artifacts/benchmark-reports/`.
- `benchmark-portfolio-summary-v0` is now implemented and validated through `examples/support/benchmark_report_support.rs`, `examples/summarize_benchmark_portfolio.rs`, and `artifacts/benchmark-reports/portfolio-summary-scenario-pack-v0-alpha.md`.
- `benchmark-candidate-wave-reporting-v0` is now implemented and validated through `examples/support/benchmark_report_support.rs`, `examples/compare_candidate_benchmark_reports.rs`, `tests/benchmark_candidate_wave_reporting_v0.rs`, and `artifacts/benchmark-reports/astar-weighted-benchmark-pack-v0-alpha-vs-c039-candidate.md`.
- `bidirectional-bfs-v0` is implemented and validated through `src/algorithms/bidirectional_bfs.rs`, the shared correctness fixture pack in `tests/correctness_fixture_pack_v0.rs`, and the canonical report artifact `artifacts/benchmark-reports/bidirectional-bfs-scenario-pack-v0-alpha.json`.
- `path-validation-helpers-v0` is implemented and validated through `tests/support/mod.rs` plus the refactored `tests/correctness_fixture_pack_v0.rs`.
- `jump-point-search-v0` was emitted from `pathfinding-algorithm-bakeoff/C013`, but it is now superseded for the current 4-way contract by `jump-point-search-cardinal-pruning-v0`, which was emitted from `C024`.
- `jump-point-search-cardinal-pruning-v0` was emitted from `pathfinding-algorithm-bakeoff/C024` and is now implemented and validated through `src/algorithms/jump_point_search.rs`, the shared correctness fixture pack in `tests/correctness_fixture_pack_v0.rs`, and the canonical report artifact `artifacts/benchmark-reports/jump-point-search-scenario-pack-v0-alpha.json`.
- `rectangular-symmetry-reduction-v0` is implemented and validated through `src/algorithms/rectangular_symmetry_reduction.rs`, the shared correctness fixture pack in `tests/correctness_fixture_pack_v0.rs`, and the canonical report artifact `artifacts/benchmark-reports/rectangular-symmetry-reduction-scenario-pack-v0-alpha.json`.
- `rectangular-symmetry-reduction-materialization-v0` was emitted from `pathfinding-algorithm-bakeoff/C016` after the kept hot-path refactor proved the remaining loss is dominated by repeated room-structure work rather than search-shape failure; `C017` reverted eager full-graph materialization, `C019` rejected broader decomposition-side precompute, `C020` and `C021` rejected emitter-level rewrites, `C022` rejected touched-room materialization, and `C023` kept only the inserted-endpoint adapter subset.
- `rectangular-symmetry-reduction-materialization-v0` is now implemented and validated through the materialized room-side structure in `src/algorithms/rectangular_symmetry_reduction.rs`, the refreshed canonical report artifact `artifacts/benchmark-reports/rectangular-symmetry-reduction-scenario-pack-v0-alpha.json`, and the updated pairwise comparison artifacts.
- `weighted-grid-and-dijkstra-v0` is now implemented and validated through weighted traversal-cost support in `src/grid.rs`, explicit path-cost support in `src/path.rs`, `src/algorithms/dijkstra.rs`, and the weighted toy correctness fixtures in `tests/weighted_cost_fixture_pack_v0.rs`.
- `weighted-benchmark-pack-v0` was emitted from `pathfinding-algorithm-bakeoff/C034` to create the first manifest-backed weighted benchmark pack and `Dijkstra` capture/comparison path without disturbing the frozen uniform benchmark pack.
- `weighted-benchmark-pack-v0` is now implemented and validated through `fixtures/weighted_benchmark_scenario_pack_v0.toml`, `src/benchmark_scenario_pack.rs`, the weighted capture-path tests in `tests/weighted_benchmark_capture_v0.rs`, and the canonical artifact `artifacts/benchmark-reports/dijkstra-weighted-benchmark-pack-v0-alpha.json`.
- `weighted-astar-v0` was emitted from `pathfinding-algorithm-bakeoff/C035` as the next bounded weighted follow-up now that the repo had a frozen weighted benchmark lane and a canonical `Dijkstra` baseline artifact.
- `weighted-astar-v0` is now implemented and validated through weighted-cost support in `src/algorithms/astar.rs`, the shared weighted toy fixture pack in `tests/weighted_cost_fixture_pack_v0.rs`, the weighted benchmark lane in `benches/baseline.rs`, and the canonical artifacts `artifacts/benchmark-reports/astar-weighted-benchmark-pack-v0-alpha.json` plus `artifacts/benchmark-reports/astar-vs-dijkstra-weighted-benchmark-pack-v0-alpha.md`.
- `weighted-benchmark-pack-expansion-v0` was emitted from `map-corpus-excavation/C003` to widen the exploratory weighted evaluator before adding another weighted algorithm family or a generalized weighted fixture-manifest packet.
- `weighted-benchmark-pack-expansion-v0` is now implemented and validated through the widened manifest in `fixtures/weighted_benchmark_scenario_pack_v0.toml`, the expanded scenario-pack verification in `tests/weighted_benchmark_scenario_pack_v0.rs`, and the refreshed weighted artifacts `artifacts/benchmark-reports/dijkstra-weighted-benchmark-pack-v0-alpha.json`, `artifacts/benchmark-reports/astar-weighted-benchmark-pack-v0-alpha.json`, and `artifacts/benchmark-reports/astar-vs-dijkstra-weighted-benchmark-pack-v0-alpha.md`.
- `weighted-correctness-fixture-pack-v0` was emitted from `correctness-oracle-matrix/C003` after the weighted semantics and frozen six-scenario weighted pack made manifest-backed weighted smoke correctness the highest-leverage next packet.
- `weighted-correctness-fixture-pack-v0` is now implemented and validated through `tests/weighted_correctness_fixture_pack_v0.rs`, the preserved weighted toy oracle surface in `tests/weighted_cost_fixture_pack_v0.rs`, and the exact-cost expectations frozen in the new integration pack.
- `weighted-astar-guidance-v0` was emitted from `pathfinding-algorithm-bakeoff/C040` after `C038` isolated the current weighted failures and `C039` showed that the strongest positive tuning signal must be gated to weighted mode so the uniform `AStar` baseline stays intact.
- `weighted-astar-guidance-v0` was implemented and evaluated, then reverted by `pathfinding-algorithm-bakeoff/C041` after the first weighted-only gate preserved uniform search-shape control but reduced the widened weighted standing from `4/6` wins to `3/6`; the failed-wave evidence is preserved under `loops/pathfinding-algorithm-bakeoff/artifacts/C041-*`.
- `weighted-astar-plateau-run-guidance-v0` was emitted from `pathfinding-algorithm-bakeoff/C042` after the repo narrowed the next branch to comb-like low-churn plateau guidance instead of another broad weighted gate, another weighted family, or wider evaluator work.
- `weighted-astar-plateau-run-guidance-v0` was implemented and evaluated, then reverted by `pathfinding-algorithm-bakeoff/C043` after the goal-cost plateau gate stayed too late to rescue the comb slice and did not engage on the warehouse slice; the failed-wave evidence is preserved under `loops/pathfinding-algorithm-bakeoff/artifacts/C043-*`.
- `weighted-astar-slack-churn-diagnostics-v0` was emitted from `pathfinding-algorithm-bakeoff/C044` after the repo chose warehouse-like stale-pop/slack diagnostics over evaluator expansion or another weighted family as the next bounded branch.
- `weighted-astar-slack-churn-diagnostics-v0` is now implemented and validated through the phase-aware diagnostics in `src/algorithms/astar.rs`, the weighted-pack assertions in `tests/weighted_benchmark_scenario_pack_v0.rs`, and the refreshed `C044` warehouse/comb/ridge evidence artifacts under `loops/pathfinding-algorithm-bakeoff/artifacts/`.
- `weighted-astar-goal-bound-pruning-v0` was emitted from `pathfinding-algorithm-bakeoff/C045` after the refreshed `C044` diagnostics proved that the warehouse weighted loss is dominated by post-goal work and all stale pops occur after first goal discovery.
- `weighted-astar-goal-bound-pruning-v0` is now implemented, evaluated, and reverted by `pathfinding-algorithm-bakeoff/C046`; the failed-wave evidence is preserved under `loops/pathfinding-algorithm-bakeoff/artifacts/C046-*`.
- `weighted-astar-post-goal-ordering-diagnostics-v0` was emitted from `pathfinding-algorithm-bakeoff/C052` after the repo chose to test whether the warehouse tail actually lives on the discovered goal-cost plateau or below it before reviving any comparator-style packet.
- `weighted-astar-post-goal-ordering-diagnostics-v0` is now implemented and validated through goal-cost-band diagnostics in `src/algorithms/astar.rs`, the refreshed weighted-pack assertions in `tests/weighted_benchmark_scenario_pack_v0.rs`, and the captured `C052` warehouse/comb/ridge ordering artifacts under `loops/pathfinding-algorithm-bakeoff/artifacts/`.
- `weighted-astar-post-goal-regrowth-diagnostics-v0` was emitted from `pathfinding-algorithm-bakeoff/C053` after the goal-cost-band evidence proved that warehouse is a sub-incumbent post-goal problem rather than a goal-cost plateau problem.
- `weighted-astar-post-goal-regrowth-diagnostics-v0` is now implemented and validated through phase-local post-goal relaxation counters in `src/algorithms/astar.rs`, the refreshed weighted inspector in `examples/inspect_weighted_astar.rs`, the widened weighted-pack assertions in `tests/weighted_benchmark_scenario_pack_v0.rs`, and the captured `C054` regrowth artifacts under `loops/pathfinding-algorithm-bakeoff/artifacts/`.
- `weighted-astar-post-goal-regrowth-composition-diagnostics-v0` was emitted from `pathfinding-algorithm-bakeoff/C055` after the repo chose to measure whether warehouse regrowth is mostly first-touch discovery or improvement churn before reopening stale-entry work.
- `weighted-astar-post-goal-regrowth-composition-diagnostics-v0` is now implemented and validated through accepted-regrowth composition counters in `src/algorithms/astar.rs`, the refreshed weighted inspector in `examples/inspect_weighted_astar.rs`, the widened weighted-pack assertions in `tests/weighted_benchmark_scenario_pack_v0.rs`, and the captured `C056` composition artifacts under `loops/pathfinding-algorithm-bakeoff/artifacts/`.
- `weighted-astar-first-touch-regrowth-slack-diagnostics-v0` was emitted from `pathfinding-algorithm-bakeoff/C057` after the repo chose to measure whether warehouse late first-touch discoveries are low-slack cleanup or predominantly positive-slack work before reopening a warehouse mechanism packet.
- `weighted-astar-first-touch-regrowth-slack-diagnostics-v0` is now implemented and validated through first-touch slack-band counters in `src/algorithms/astar.rs`, the refreshed weighted inspector in `examples/inspect_weighted_astar.rs`, the widened weighted-pack assertions in `tests/weighted_benchmark_scenario_pack_v0.rs`, and the captured `C058` slack artifacts under `loops/pathfinding-algorithm-bakeoff/artifacts/`.
- `uniform-benchmark-correctness-fixture-pack-v0` was emitted from `correctness-oracle-matrix/C004` after the repo chose to extend manifest-backed smoke correctness from the weighted pack to the frozen uniform benchmark pack rather than leaving the uniform lane benchmark-heavy and oracle-light.
- `uniform-benchmark-correctness-fixture-pack-v0` is now implemented and validated through `tests/uniform_benchmark_correctness_fixture_pack_v0.rs`, the shared helpers in `tests/support/mod.rs`, and the frozen uniform scenario pack loaded through the public benchmark-scenario-pack API.
- `continuous-polygonal-foundation-v0` was emitted from `pathfinding-algorithm-bakeoff/C060` after the repo chose to open the deferred continuous lane behind a stable polygon-scene API/corpus/oracle packet instead of forcing another under-bounded weighted mechanism branch.
- `continuous-polygonal-foundation-v0` is now implemented and validated through `src/polygonal.rs`, `fixtures/polygon_scene_pack_v0.toml`, `tests/continuous_polygonal_foundation_v0.rs`, and the stricter continuous geometry/oracle validation unit coverage inside `src/polygonal.rs`.
- `polygon-scene-pack-expansion-v0` was emitted from `pathfinding-algorithm-bakeoff/C062` to widen the deterministic continuous evaluator before direct algorithm work.
- `polygon-scene-pack-expansion-v0` is now implemented and validated through `fixtures/polygon_scene_pack_v0.toml`, `tests/continuous_polygonal_foundation_v0.rs`, and the widened six-scene exact/no-path manifest.
- `visibility-graph-v0` was emitted from `pathfinding-algorithm-bakeoff/C066` and is now implemented and validated through `src/continuous.rs`, `src/polygonal.rs`, `src/visibility_graph.rs`, `tests/support/mod.rs`, and `tests/visibility_graph_v0.rs`.
- `topological-fracture-search-v0` was emitted from `pathfinding-algorithm-bakeoff/C064`, deferred by `C065` plus `C066` until the repo had a canonical exact comparator, reactivated by `C068`, and is now implemented and validated through `src/topological_fracture_search.rs`, `src/lib.rs`, and `tests/topological_fracture_search_v0.rs`.
- `continuous-algorithm-comparison-benchmark-v0` was emitted from `pathfinding-algorithm-bakeoff/C070` after the repo landed both exact continuous algorithms and chose benchmark/reporting as the next higher-leverage packet before another continuous family.
- `continuous-algorithm-comparison-benchmark-v0` is now implemented and validated through `benches/baseline.rs`, `examples/capture_benchmark_report.rs`, `examples/compare_benchmark_reports.rs`, `tests/continuous_benchmark_capture_v0.rs`, `tests/continuous_benchmark_comparison_v0.rs`, and the canonical continuous artifacts in `artifacts/benchmark-reports/`.
- `continuous-shortest-path-map-v0` was emitted from `pathfinding-algorithm-bakeoff/C072` after the first continuous benchmark wave established a canonical exact baseline and the repo chose repeated-query exact polygonal work over immediate TFS tuning or navmesh substrate work.
- `continuous-shortest-path-map-v0` is now implemented and validated through
  `src/shortest_path_map.rs`, the source/goal validation helpers in
  `src/polygonal.rs`, and `tests/continuous_shortest_path_map_v0.rs`.
- `navmesh-foundation-v0` was emitted from `pathfinding-algorithm-bakeoff/C074`
  after the repo chose to freeze a deterministic navmesh contract before
  `polyanya-v0` or any broader navmesh family.
- `navmesh-foundation-v0` is now implemented and validated through
  `src/navmesh.rs`, `fixtures/navmesh_pack_v0.toml`, and
  `tests/navmesh_foundation_v0.rs`.
- `navmesh-exact-search-contract-v0` was emitted from
  `pathfinding-algorithm-bakeoff/C076` after the repo confirmed that the
  current navmesh geometry is sufficient, but the exact navmesh
  search/evaluator surface is still missing before `polyanya-v0` can land
  honestly.
- `navmesh-exact-search-contract-v0` is now implemented and validated through
  `src/navmesh.rs`, `fixtures/navmesh_pack_v0.toml`,
  `tests/navmesh_exact_search_contract_v0.rs`, and the shared navmesh helpers
  in `tests/support/mod.rs`.
- `polyanya-v0` is now implemented and validated through `src/polyanya.rs`,
  the crate export in `src/lib.rs`, and the starter-pack integration coverage
  in `tests/polyanya_v0.rs`.
- `navmesh-exact-mesh-adapter-v0` was emitted from
  `pathfinding-algorithm-bakeoff/C079` after the repo kept the first Polyanya
  wave and reranked the next continuous refill toward extracting the reusable
  exact mesh-adapter bridge before later pragmatic navmesh families; it is now
  implemented and validated on `main`.
- `benchmark-capture-reliability-v0` was emitted from `pathfinding-algorithm-bakeoff/C029` to harden benchmark report capture after the earlier full-suite recapture left BFS without the expected Criterion directories and required a targeted rerun.
- `benchmark-capture-reliability-v0` is now implemented and validated through `src/benchmark_capture.rs`, the hardened `examples/capture_benchmark_report.rs`, and the deterministic verification in `tests/benchmark_capture_reliability_v0.rs`.
