# Program handoff

Last updated: 2026-04-06T09:38:17Z

## Current focus
- `community-benchmark-atlas-v0` is implemented and validated as a
  provenance-aware Condor-owned derived atlas over local benchmark families
  informed by Moving AI and Iron Harvest. It landed
  `src/community_benchmark_atlas.rs`,
  `fixtures/community_benchmark_derived_scenario_pack_v0.toml`,
  `examples/capture_community_benchmark_atlas.rs`,
  `tests/community_benchmark_atlas_v0.rs`,
  `docs/community-benchmark-atlas-v0.md`, and
  `artifacts/catalogs/community-benchmark-atlas-v0.json`.
- `condor-lab-tui-v0/T001` is now the next ready bounded packet. The TUI spec
  depends on the landed derived atlas substrate rather than vendored upstream
  corpus formats and can now browse normalized family/scenario rows directly.
- `moving-goal-replanning-foundation-v0` is implemented and validated as the
  sibling mutable-goal surface beside the landed fixed-goal interpolated
  replanning contract.
- `field-d-star-moving-goal-v0` is implemented and validated as the first
  moving-goal descendant on the landed interpolated mutable-goal replanning
  lane.
- `partial-path-replanning-foundation-v0` is implemented and validated as the
  shared partial-path result/helper substrate on the interpolated replanning
  lane.
- `loops/partial-path-return-surface-selection/` `C002` emitted
  `partial-path-replanning-foundation-v0`, and that packet is now landed.
- `field-d-star-partial-path-v0` is implemented and validated as the first
  direct partial-path descendant on the landed interpolated replanning
  surface.
- `fallback-replanning-foundation-v0` is implemented and validated as the
  shared fallback result/helper substrate for degenerate start-only
  unreachable witnesses on the interpolated replanning lane.
- `loops/fallback-return-surface-selection/` `C001` emitted
  `fallback-replanning-foundation-v0`, and that packet is now landed.
- `loops/grand-plan-integration/` `C018` reranked from the post-fallback
  foundation baseline and emitted `field-d-star-fallback-v0` as the next
  ready bounded descendant.
- `field-d-star-fallback-v0` is implemented and validated as the first direct
  fallback descendant on the landed interpolated replanning surface.
- `loops/post-cost-aware-selection/` `C004` emitted
  `tra-star-waypoint-database-fixed-admission-threshold-v0` as one concrete
  post-cost-aware practical-navmesh descendant on the landed segmented
  cost-aware cache shape.
- `tra-star-waypoint-database-fixed-admission-threshold-v0` is implemented and
  validated as the fixed-threshold admission descendant on the landed prepared
  practical-navmesh substrate.
- `loops/post-fixed-admission-threshold-selection/` `C001` emitted
  `tra-star-waypoint-database-fixed-promotion-rule-v0` as one concrete
  post-threshold practical-navmesh descendant on the landed fixed-admission-
  threshold cache substrate.
- `tra-star-waypoint-database-fixed-promotion-rule-v0` is implemented and
  validated as the fixed-promotion descendant on the landed prepared
  practical-navmesh substrate.
- `loops/post-fixed-promotion-selection/` `C001` emitted
  `tra-star-waypoint-database-fixed-demotion-rule-v0` as one concrete
  post-promotion practical-navmesh descendant on the landed fixed-promotion
  cache substrate.
- `tra-star-waypoint-database-fixed-demotion-rule-v0` is implemented and
  validated as the fixed-demotion descendant on the landed prepared
  practical-navmesh substrate.
- `tra-star-waypoint-database-policy-profile-v1` is implemented and validated
  as the stable `V1` waypoint-cache policy surface on the landed prepared
  practical-navmesh substrate.
- `solver-portfolio-api-v0` is implemented and validated as the thin
  user-facing recommendation facade over the repo’s current best-current
  picks.
- `solver-portfolio-integration-guide-v0` is implemented and validated as the
  canonical guide for applying `SolverPortfolio` recommendations to Condor's
  split public APIs.
- `solver-portfolio-catalog-v0` is implemented and validated as the reusable
  shared catalog surface for the landed `SolverPortfolio` recommendation
  matrix and next-step guidance.
- `solver-portfolio-catalog-export-v0` is implemented and validated as the
  canonical machine-readable export surface for the landed solver portfolio
  catalog.
- `interpolated-replanning-capture-catalog-v0` is implemented and validated as
  the stable capture/report catalog for the landed fixed-goal, moving-goal,
  partial-path, and fallback interpolated replanning surfaces.
- `consumer-surface-index-v0` is implemented and validated as the stable
  discovery index over the landed solver-portfolio and replanning consumer
  packet set.
- `loops/grand-plan-integration/` `C032` reranked from the post-
  `consumer-surface-index-v0` baseline and closed `blocked`; that remains the
  last cross-branch rerank before the direct `public-readiness` setup pass.
- `public-readiness` is now the active top-level productization pivot above
  the landed solver-portfolio, discovery, and capture surfaces.
- The emitted execution-ready branch order is:
  `public-surface-audit-v0` -> `public-api-curation-v0` ->
  `quickstart-suite-v0` -> `benchmark-scorecard-v0` ->
  `stability-matrix-v0` -> `release-readiness-v0`.
- `public-surface-audit-v0` is implemented and validated as the canonical
  baseline inventory over the current external-facing crate,
  recommendation, discovery, and capture surfaces.
- `public-api-curation-v0` is implemented and validated as the curated external
  entrypoint map over the audited surfaces. It landed
  `docs/public-api-curation-v0.md`, refreshed [`README.md`](README.md), and
  `tests/public_api_curation_v0.rs`, proving the recommended imports remain
  reachable and that the README now points at the curated map, solver-portfolio
  guide, discovery index, and capture catalog.
- `quickstart-suite-v0` is implemented and validated through
  `docs/quickstart-suite-v0.md`, `examples/quickstart_suite.rs`, and
  `tests/quickstart_suite_v0.rs`.
- `benchmark-scorecard-v0` is implemented and validated through
  `docs/benchmark-scorecard-v0.md`, `examples/capture_benchmark_scorecard.rs`,
  `tests/benchmark_scorecard_v0.rs`, and `artifacts/catalogs/benchmark-scorecard-v0.json`.
- `stability-matrix-v0` is implemented and validated through
  `docs/stability-matrix-v0.md`, `examples/capture_stability_matrix.rs`,
  `tests/stability_matrix_v0.rs`, and `artifacts/catalogs/stability-matrix-v0.json`.
- `release-readiness-v0` is implemented and validated through
  `docs/release-readiness-v0.md`, `examples/capture_release_readiness.rs`,
  `tests/release_readiness_v0.rs`, and `artifacts/catalogs/release-readiness-v0.json`.
- The `public-readiness` chain is complete; wait for the next loop rerank or
  research-driven packet before selecting a fresh control-plane target.
- `loops/post-cost-aware-selection/` `C001` remains `blocked`; no bounded
  post-cost-aware practical-navmesh descendant can be emitted honestly because
  the remaining repo-grounded options are still broader scored/cost-aware
  versus broader multi-tier families.
- `loops/post-cost-aware-selection/` `C002` rechecked that parked branch and
  stayed `blocked`; the landed cost-aware eviction packet already consumes the
  obvious segmented-plus-scored reuse-first slice, so the remaining options
  are still broader policy families rather than one concrete descendant.
- `loops/post-cost-aware-selection/` `C003` sharpened the parked branch to
  admission/retention as the next decision surface and still stayed
  `blocked`; the repo does not yet document one concrete post-cost-aware
  descendant strongly enough to emit without guessing.
- `loops/post-cost-aware-selection/` `C004` narrowed that branch to one fixed
  admission threshold and emitted
  `specs/tra-star-waypoint-database-fixed-admission-threshold-v0/`, which is
  now landed.
- `pathfinding-algorithm-bakeoff/C080` reranked from the live post-adapter
  baseline and closed `blocked`; the reusable exact navmesh adapter checkpoint
  plus its emitted follow-on wave are already landed, and no next ready
  exploratory packet is repo-grounded yet.
- Execution mode: adaptive (cap: 1, bundle depth: 1)

## Reservations
- (none)

## In progress tasks
- (none)

## Next ready tasks
- `08-condor-lab-tui-v0/T001`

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
- (none)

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

## 2026-03-15 — practical-navmesh narrowing

- `channel-search-family-v0` remains deferred because it still bundles multiple tradeoff descendants.
- The next active bounded packet is `channel-search-v0`: static navmesh, single-shot `Channel Search`, reuse-first corridor and funnel substrate, no preprocessing-heavy acceleration, no `TA*`, no `TRA*`.
- Worker lease reserved: `T002` in `specs/channel-search-v0/tasks.md` owned by `worker:019cf1ca-20bd-7112-b7d3-ffe30e7834b6`.

## 2026-03-15 — channel-search-v0 complete

- `channel-search-v0` is implemented and closed.
- Landed surfaces: `src/algorithms/channel_search.rs`, `tests/channel_search_v0.rs`, `examples/capture_benchmark_report.rs`, `benches/baseline.rs`.
- Generated artifact: `artifacts/benchmark-reports/channel-search-navmesh-benchmark-pack-v0-alpha.json`.
- Validation closed with `cargo clean`, targeted channel-search test coverage, one narrow Criterion benchmark, `cargo fmt --all`, and `cargo clippy --all-targets --all-features -- -D warnings`.
- Next planning recommendation from read-only scout: use a short selection loop to emit `ta-star-v0`; keep `TRA*` and the rebundled family deferred.

## 2026-03-15 — ta-star-v0 emitted and reserved

- `loops/ta-star-selection/` cycle `C001` emitted `ta-star-v0` as the next bounded pragmatic navmesh descendant.
- `ta-star-v0` is restricted to query-local repeated refinement on static navmesh.
- Keep deferred: `TRA*`, offline or persistent preprocessing-heavy acceleration, cross-query refinement reuse, and rebundled family rollout.
- Worker lease reserved: `T001` in `specs/ta-star-v0/tasks.md` owned by `worker:019cf1f3-b3df-78a0-8ca5-56a87efb7ab4`.

## 2026-03-15 — ta-star-v0 complete

- `ta-star-v0` is implemented and closed.
- Landed surfaces: `src/algorithms/ta_star.rs`, `src/algorithms/channel_search.rs`, `tests/ta_star_v0.rs`, `examples/capture_benchmark_report.rs`, `benches/baseline.rs`.
- Generated artifact: `artifacts/benchmark-reports/ta-star-navmesh-benchmark-pack-v0-alpha.json`.
- Validation closed with `cargo clean`, targeted `ta-star` test coverage, one narrow Criterion benchmark, `cargo fmt --all`, and `cargo clippy --all-targets --all-features -- -D warnings`.
- Next control-plane step is no longer implementation-ready: it needs a new narrowing loop for the third pragmatic navmesh descendant beyond `ta-star-v0`.

## 2026-03-15 — post-ta-star constraint

- After `ta-star-v0`, the next pragmatic-navmesh packet is not implementation-ready as `tra-star-v0`.
- Current repo evidence points to a prepared-navmesh substrate packet first: the navmesh API is still one-shot, while preprocessing-aware lanes elsewhere use explicit builder/prepared surfaces.
- Keep deferred until that substrate is narrowed: `TRA*`, offline or persistent preprocessing-heavy acceleration, and family rebundling.

## 2026-03-15 — prepared-navmesh-foundation-v0 emitted

- `loops/prepared-navmesh-selection/` cycle `C001` emitted `prepared-navmesh-foundation-v0` as the next bounded packet.
- The packet is a substrate step only: reusable builder/prepared navmesh control surface, deterministic build error semantics, and preserved current query semantics.
- Keep deferred: direct `TRA*`, descendant-specific preprocessing-heavy algorithm policy, cross-family rebundling, and broader benchmark/report rollout.
- First ready task: `T001` in `specs/prepared-navmesh-foundation-v0/tasks.md`.

## 2026-03-15 — prepared-navmesh-foundation-v0 reserved

- `T001` in `specs/prepared-navmesh-foundation-v0/tasks.md` is now reserved for `worker:019cf216-772e-7e22-85f3-75c963cd78c2`.
- Scope is still limited to the reusable builder/prepared navmesh control surface plus targeted deterministic coverage.

## 2026-03-15 — prepared-navmesh-foundation-v0 complete

- `prepared-navmesh-foundation-v0` is implemented and closed.
- Landed surfaces: `src/navmesh/prepared.rs`, `src/navmesh/mod.rs`, `src/lib.rs`, `tests/prepared_navmesh_foundation_v0.rs`.
- Validation closed with `cargo clean`, targeted prepared-navmesh coverage, `cargo fmt --all`, and `cargo clippy --all-targets --all-features -- -D warnings`.
- Next control-plane move is a descendant packet on top of this prepared substrate; direct family rebundling remains deferred.

## 2026-03-15 — tra-star-v0 emitted and reserved

- `loops/tra-star-selection/` cycle `C001` emitted `tra-star-v0` as the first preprocessing-aware pragmatic-navmesh descendant above `prepared-navmesh-foundation-v0`.
- `tra-star-v0` stays bounded to one prepared `TRA*` strategy and leaves family rebundling plus unrelated preprocessing-heavy policy choices deferred.
- Worker lease reserved: `T001` in `specs/tra-star-v0/tasks.md` owned by `worker:019cf226-3d36-7113-a661-71a136792b8d`.

## 2026-03-15 — tra-star-v0 complete

- `tra-star-v0` is implemented and closed.
- Landed surfaces: `src/algorithms/tra_star.rs`, `src/navmesh/prepared.rs`, `src/lib.rs`, `tests/tra_star_v0.rs`, `examples/capture_benchmark_report.rs`, `benches/baseline.rs`.
- Validation closed with `cargo clean`, targeted `tra_star_v0` coverage, preprocess/query Criterion runs for `tra-star`, `cargo fmt --all`, and `cargo clippy --all-targets --all-features -- -D warnings`.
- The pragmatic navmesh lane now has landed bounded descendants for `channel-search-v0`, `ta-star-v0`, `prepared-navmesh-foundation-v0`, and `tra-star-v0`.

## 2026-03-15 — grand-plan-integration C004 complete

- `grand-plan-integration/C004` reranked the post-practical-navmesh program state and emitted `anya-v0` as the next ready packet.
- `anya-v0` is now ready in `specs/anya-v0/`.
- Recommended next reservation: `T001` in `specs/anya-v0/tasks.md`.
- Keep deferred: `field-d-star-v0` until a float/interpolated replanning surface is justified, plus broader pragmatic-navmesh family rebundling until one concrete post-`tra-star-v0` descendant clearly outranks the rest.

## 2026-03-15 — anya-v0 T001 reserved

- `anya-v0/T001` is now reserved for `worker:019cf268-deca-7f73-b490-847ffc57385f`.
- Scope is limited to the bounded `Anya` descendant on the shared `AnyAnglePathfinder` contract plus the minimal task-ledger update for `T001`.

## 2026-03-15 — anya-v0 complete

- `anya-v0` is now implemented and closed.
- Landed surfaces: `src/algorithms/anya.rs`, `src/algorithms/mod.rs`, `src/lib.rs`, `tests/anya_v0.rs`, `examples/capture_benchmark_report.rs`, `benches/baseline.rs`, `artifacts/benchmark-reports/anya-any-angle-benchmark-pack-v0-alpha.json`.
- Validation closed with `cargo test --test anya_v0`, `cargo fmt --all`, and `cargo clippy --all-targets --all-features -- -D warnings`.
- Next control-plane move is to reopen `grand-plan-integration` and rerank `field-d-star-v0` against a narrower post-`tra-star-v0` practical-navmesh follow-on.

## 2026-03-15 -- post-tra-star-selection C001 complete

- `loops/post-tra-star-selection/` cycle `C001` completed with `emit-spec`.
- Emitted packet: `specs/tra-star-portal-transition-cache-v0/`.
- Why this packet outranked nearest practical-navmesh alternatives:
  - it reuses landed prepared portal/corridor substrate and current navmesh preprocess/query benchmark-report surfaces immediately
  - it narrows to one implementation-ready policy instead of reopening a
    multi-policy cache family
  - waypoint-database and broader cache-family branches still require an
    unresolved policy narrowing step
  - mesh-repartitioning remains a substrate-changing branch, not a reuse-first
    follow-on
- Keep deferred: `field-d-star-v0` until float/interpolated movement and
  evaluation widening is justified, plus practical-navmesh family rebundling
  beyond this one descendant.

## 2026-03-15 -- tra-star-portal-transition-cache-v0 complete

- `tra-star-portal-transition-cache-v0` `T001` through `T003` are now closed.
- Landed surfaces: `src/algorithms/tra_star.rs`, `src/lib.rs`,
  `examples/capture_benchmark_report.rs`, `benches/baseline.rs`,
  `tests/tra_star_portal_transition_cache_v0.rs`.
- Canonical artifact: `artifacts/benchmark-reports/tra-star-portal-transition-cache-navmesh-benchmark-pack-v0-alpha.json`.
- Validation closed with `cargo test --test tra_star_portal_transition_cache_v0`,
  `cargo bench --bench baseline -- tra-star`, `cargo fmt --all`, and
  `cargo clippy --all-targets --all-features -- -D warnings`.
- Keep deferred: `field-d-star-v0` (float/interpolated widening) and broader
  practical-navmesh family rebundling beyond this bounded cache descendant.

## 2026-03-15 -- waypoint-database-selection C001 complete

- `loops/waypoint-database-selection/` cycle `C001` completed with
  `emit-spec`.
- Emitted packet: `specs/tra-star-waypoint-database-static-v0/`.
- Ranked above nearest waypoint-policy alternatives because:
  - it picks one concrete construction policy (deterministic prepare-time
    static waypoint database) plus one concrete invalidation policy
    (rebuild-only on prepared-artifact rebuild)
  - it reuses landed prepared substrate and existing navmesh
    preprocess/query benchmark-report surfaces without new contract/substrate
    redesign
  - lazy insertion and adaptive/multi-tier waypoint alternatives still carry
    unresolved policy tuning ambiguity
- Recommended next reservation: `T001` in
  `specs/tra-star-waypoint-database-static-v0/tasks.md`.
- Keep deferred: `field-d-star-v0` pending float/interpolated widening,
  cross-query cache-family rebundling, mesh-repartitioning substrate work, and
  dynamic-navmesh update handling.

## 2026-03-15 — tra-star-waypoint-database-static-v0 complete

- `tra-star-waypoint-database-static-v0` is now implemented and closed.
- Landed surfaces: `src/algorithms/tra_star.rs`, `src/lib.rs`, `tests/tra_star_waypoint_database_static_v0.rs`, `benches/baseline.rs`, and `examples/capture_benchmark_report.rs`.
- Validation closed with `cargo test --test tra_star_waypoint_database_static_v0`, `cargo bench --bench baseline -- tra-star`, `cargo fmt --all`, and `cargo clippy --all-targets --all-features -- -D warnings`.
- Next honest control-plane move is a fresh rerank between `field-d-star-v0` and the next post-waypoint practical-navmesh follow-on; do not guess the direct successor yet.

## 2026-03-15 — grand-plan-integration C006 blocked

- `loops/grand-plan-integration/` cycle `C006` completed with `blocked` and emitted no spec.
- `field-d-star-v0` remains deferred because no bounded float/interpolated replanning-surface widening packet is narrowed enough yet.
- Post-waypoint practical-navmesh remains under-narrowed with no implementation-ready successor after `tra-star-waypoint-database-static-v0`.
- Single unresolved control-plane gap: one concrete post-waypoint practical-navmesh descendant is not yet selected.
- Leading next move: run `loops/post-waypoint-selection/` `C001`.

## 2026-03-15 — post-waypoint-selection C001 emit-spec

- `loops/post-waypoint-selection/` cycle `C001` completed with `emit-spec`.
- Emitted packet: `specs/tra-star-waypoint-database-lazy-query-v0/`.
- Selection stayed constrained to reuse-first post-waypoint practical-navmesh
  variants and chose query-local lazy waypoint insertion over adaptive/multi-
  tier or bundled policy alternatives.
- Next active work: reserve `T001` in
  `specs/tra-star-waypoint-database-lazy-query-v0/tasks.md`.
- Keep deferred: adaptive/multi-tier waypoint policy families, hybrid
  waypoint-plus-bundle packets, mesh-repartitioning, and `field-d-star-v0`.

## 2026-03-15 — tra-star-waypoint-database-lazy-query-v0 landed

- `tra-star-waypoint-database-lazy-query-v0` is now implemented and closed.
- Landed surfaces: `src/algorithms/tra_star.rs`, `src/lib.rs`, `tests/tra_star_waypoint_database_lazy_query_v0.rs`, `examples/capture_benchmark_report.rs`, `benches/baseline.rs`.
- Defer stance remains: keep adaptive/multi-tier waypoint policy families, hybrid waypoint bundles, mesh-repartitioning, and `field-d-star-v0` deferred.
- Next honest control-plane move: reopen `loops/grand-plan-integration/` for one fresh rerank from the new post-lazy-waypoint baseline.

## 2026-03-15 — grand-plan-integration C007 blocked

- `loops/grand-plan-integration/` cycle `C007` completed with `blocked` and emitted no spec.
- `field-d-star-v0` remains deferred pending bounded float/interpolated replanning-surface widening.
- Practical-navmesh is still the leading immediate lane, but one concrete post-lazy-query descendant remains unselected.
- Single unresolved control-plane gap: select one concrete reuse-first post-lazy-query practical-navmesh descendant.
- Next honest move: run `loops/post-lazy-waypoint-selection/` `C001`.

## 2026-03-15 — post-lazy-waypoint-selection C001 emit-spec

- `loops/post-lazy-waypoint-selection/` cycle `C001` completed with `emit-spec`.
- Emitted packet: `specs/tra-star-waypoint-database-adaptive-lru-v0/`.
- Selection stayed constrained to reuse-first post-lazy-query practical-navmesh
  variants and chose fixed-capacity single-tier LRU waypoint retention over
  multi-tier/scored or bundled policy alternatives.
- Next active work: reserve `T001` in
  `specs/tra-star-waypoint-database-adaptive-lru-v0/tasks.md`.

## 2026-03-15 — tra-star-waypoint-database-adaptive-lru-v0 landed

- `tra-star-waypoint-database-adaptive-lru-v0` is now implemented and closed.
- Landed surfaces: `src/algorithms/tra_star.rs`, `src/lib.rs`, `tests/tra_star_waypoint_database_adaptive_lru_v0.rs`, `examples/capture_benchmark_report.rs`, `benches/baseline.rs`.
- Defer stance remains: keep multi-tier/scored waypoint policy families, hybrid waypoint bundles, mesh-repartitioning, and `field-d-star-v0` deferred.
- Next honest control-plane move: reopen `loops/grand-plan-integration/` for one fresh rerank from the post-adaptive-lru baseline.

## 2026-03-15 — grand-plan-integration C008 blocked

- `loops/grand-plan-integration/` cycle `C008` completed with `blocked`; no spec emitted.
- Post-adaptive-LRU rerank result: `field-d-star-v0` remains deferred on bounded float/interpolated widening, and practical-navmesh still needs one concrete post-adaptive-LRU descendant selection.
- Single unresolved control-plane gap: one concrete reuse-first post-adaptive-LRU practical-navmesh descendant is not selected.
- Next honest move: run one short post-adaptive-LRU practical-navmesh narrowing cycle and select exactly one concrete descendant.

## 2026-03-15 — post-adaptive-lru-selection C001 emit-spec

- `loops/post-adaptive-lru-selection/` cycle `C001` completed with `emit-spec`.
- Emitted packet: `specs/tra-star-waypoint-database-two-tier-lru-v0/`.
- Selection stayed constrained to reuse-first post-adaptive-LRU practical-navmesh variants and chose one bounded fixed-capacity two-tier segmented-LRU policy over scored/cost-aware and bundled alternatives.
- Next active work: reserve `T001` in `specs/tra-star-waypoint-database-two-tier-lru-v0/tasks.md`.
- Keep deferred: scored waypoint-policy families, broader multi-tier variants beyond this one fixed shape, hybrid bundles, mesh-repartitioning, and `field-d-star-v0`.

## 2026-03-15 — tra-star-waypoint-database-two-tier-lru-v0 landed

- `specs/tra-star-waypoint-database-two-tier-lru-v0/` `T001` is implemented and closed.
- Landed surfaces: `src/algorithms/tra_star.rs`, `src/lib.rs`, `tests/tra_star_waypoint_database_two_tier_lru_v0.rs`, `examples/capture_benchmark_report.rs`, `benches/baseline.rs`.
- Validation closed with `cargo test --test tra_star_waypoint_database_two_tier_lru_v0`, `cargo bench --bench baseline -- tra-star`, `cargo fmt --all`, and `cargo clippy --all-targets --all-features -- -D warnings`.
- Next honest control-plane move: rerun `loops/grand-plan-integration/` for one fresh rerank from the post-two-tier-LRU baseline.

## 2026-03-15 — grand-plan-integration C009 blocked

- `loops/grand-plan-integration/` cycle `C009` completed with `blocked`; no spec emitted.
- Post-two-tier-LRU rerank result: `field-d-star-v0` remains deferred on bounded float/interpolated widening, and practical-navmesh still needs one concrete post-two-tier-LRU descendant selection.
- Single unresolved control-plane gap: one concrete reuse-first post-two-tier-LRU practical-navmesh descendant is not selected.
- Next honest move: run one short post-two-tier-LRU practical-navmesh narrowing cycle and select exactly one concrete descendant.

## 2026-03-15 — post-two-tier-lru-selection C001 emit-spec

- `loops/post-two-tier-lru-selection/` cycle `C001` completed with `emit-spec`.
- Emitted packet: `specs/tra-star-waypoint-database-cost-aware-eviction-v0/`.
- Selection stayed constrained to reuse-first post-two-tier-LRU practical-navmesh variants and chose one bounded deterministic fixed-formula cost-aware eviction policy over broader policy-family and bundled alternatives.
- Next active work: reserve `T001` in `specs/tra-star-waypoint-database-cost-aware-eviction-v0/tasks.md`.
- Keep deferred: broader scored/cost-aware policy families, broader multi-tier families, hybrid bundles, mesh-repartitioning, and `field-d-star-v0`.

## 2026-03-15 — tra-star-waypoint-database-cost-aware-eviction-v0 landed

- `specs/tra-star-waypoint-database-cost-aware-eviction-v0/` `T001` is implemented and closed.
- Landed surfaces: `src/algorithms/tra_star.rs`, `src/lib.rs`, `tests/tra_star_waypoint_database_cost_aware_eviction_v0.rs`, `examples/capture_benchmark_report.rs`, `benches/baseline.rs`.
- Validation closed with `cargo test --test tra_star_waypoint_database_cost_aware_eviction_v0`, `cargo bench --bench baseline -- tra-star`, `cargo fmt --all`, and `cargo clippy --all-targets --all-features -- -D warnings`.
- Next honest control-plane move: rerun `loops/grand-plan-integration/` for one fresh rerank from the post-cost-aware baseline.

## 2026-03-15 — grand-plan-integration C010 blocked

- `loops/grand-plan-integration/` cycle `C010` completed with `blocked`; no spec emitted.
- Post-cost-aware rerank result: `field-d-star-v0` remains deferred on bounded float/interpolated widening, and practical-navmesh remains narrowed only to family-level post-cost-aware follow-ons.
- Single unresolved control-plane gap: one concrete reuse-first post-cost-aware practical-navmesh descendant is not selected.
- Next honest move: run one short post-cost-aware practical-navmesh narrowing cycle and keep blocked if the repo still cannot narrow beyond family-level buckets.

## 2026-03-15 — post-cost-aware-selection C001 blocked

- `loops/post-cost-aware-selection/` cycle `C001` completed with `blocked`; no spec emitted.
- The repo evidence after `tra-star-waypoint-database-cost-aware-eviction-v0` still supports only broader scored/cost-aware versus broader multi-tier waypoint-policy families, not one concrete descendant.
- Keep deferred: `field-d-star-v0`, hybrid bundles, mesh-repartitioning, and any broader policy-family rebundling.
- Current honest state: no implementation-ready next spec exists on the post-cost-aware practical-navmesh branch.

## 2026-03-15 — field-d-star-surface-selection C001 emit-spec

- `loops/field-d-star-surface-selection/` cycle `C001` completed with
  `emit-spec`.
- Emitted packet: `specs/interpolated-replanning-foundation-v0/`.
- Selection stayed constrained to one bounded pre-`FieldDStar` widening packet
  and chose a sibling float/interpolated replanning foundation over direct
  `field-d-star-v0` or broader replanning-family work.
- Next active work: reserve `T001` in
  `specs/interpolated-replanning-foundation-v0/tasks.md`.
- Keep deferred: direct `field-d-star-v0`, moving-goal variants, partial-path
  variants, and broad replanning rebundling.
- 2026-03-16: `replanning-result-surface-selection/C001` emitted
  `interpolated-replanning-shared-result-surface-v0` as the next concrete
  replanning rebundling descendant. Scope is limited to one shared helper /
  result surface for already-landed interpolated `Found`, `PartialPath`, and
  `Fallback` outcomes across fixed-goal and moving-goal lanes; search
  semantics, heuristic policy, mutable-start policy, practical-navmesh work,
  and broader replanning family rebundling remain deferred.

- 2026-03-16: `interpolated-replanning-shared-result-surface-v0` is now
  implemented and validated through `src/replanning.rs`, `src/lib.rs`,
  `examples/capture_replan_report.rs`, and
  `tests/interpolated_replanning_shared_result_surface_v0.rs`.

## 2026-03-17 roadmap setup
- `future-expansion` is now the next emitted branch after the completed
  `public-readiness` chain.
- The execution-ready order is:
  `07-community-benchmark-atlas-v0` -> `08-condor-lab-tui-v0` ->
  `09-preprocessed-grid-foundation-v0` -> `10-mapf-foundation-v0` ->
  `11-dynamic-navmesh-update-foundation-v0` ->
  `12-benchmark-progress-tracker-v0`.
- `07-community-benchmark-atlas-v0` is the exact next packet to reserve.
