# Specs

Bounded implementation work belongs here after loops emit concrete change
packets.

Current state:

- completed specs:
  - `correctness-fixture-pack-v0`: starter integration-style correctness fixture pack implemented against the current public pathfinding API
  - `scenario-pack-manifest-v0`: first repo-tracked benchmark scenario pack manifest implemented and wired into the baseline bench
  - `benchmark-report-schema-v0`: first canonical JSON benchmark capture path implemented with a repo-tracked BFS report artifact
  - `astar-v0`: first alternate shortest-path algorithm implemented and validated against the starter correctness pack
  - `algorithm-comparison-benchmark-v0`: BFS and A* now benchmark and report under the same frozen scenario-pack flow
  - `benchmark-portfolio-summary-v0`: canonical multi-algorithm portfolio summary tooling implemented and the first three-algorithm uniform summary artifact tracked in-repo
  - `benchmark-candidate-wave-reporting-v0`: canonical same-algorithm candidate-wave reporting implemented, including the weighted `AStar` alpha-versus-`C039` comparison artifact
  - `bidirectional-bfs-v0`: bidirectional BFS now joins BFS and A* in the shared correctness and benchmark/report flow
  - `path-validation-helpers-v0`: reusable integration-test helpers now centralize valid-path, exact-cost, and no-path assertions
  - `rectangular-symmetry-reduction-v0`: first 4-connected symmetry-reduction baseline implemented, benchmarked, and kept as a measured portfolio algorithm
  - `rectangular-symmetry-reduction-materialization-v0`: query-local room-side materialization implemented, benchmarked, and kept as the new canonical RSR specialist baseline
  - `jump-point-search-cardinal-pruning-v0`: first bounded 4-way JPS descendant implemented, benchmarked, and kept as a measured portfolio baseline
  - `benchmark-capture-reliability-v0`: Criterion artifact coverage validation and rerun guidance implemented, with deterministic failure-mode tests and shared capture-path validation
  - `weighted-grid-and-dijkstra-v0`: weighted traversal-cost foundation plus `Dijkstra` implemented and validated without changing the canonical benchmark pack yet
  - `weighted-benchmark-pack-v0`: first weighted benchmark scenario-pack plus canonical weighted `Dijkstra` report artifact implemented without disturbing the frozen uniform pack
  - `weighted-astar-v0`: first weighted heuristic-search competitor implemented, benchmarked, and captured against the frozen weighted `Dijkstra` baseline
  - `weighted-benchmark-pack-expansion-v0`: widened the exploratory weighted evaluator from three to six deterministic scenarios and refreshed the canonical weighted comparison artifacts
  - `weighted-correctness-fixture-pack-v0`: manifest-backed weighted smoke correctness implemented across the frozen six-scenario weighted pack while preserving the existing weighted toy no-path oracle
  - `uniform-benchmark-correctness-fixture-pack-v0`: manifest-backed uniform smoke correctness implemented across the frozen five-scenario uniform pack while preserving the existing uniform toy no-path oracle
  - `weighted-astar-guidance-v0`: weighted-only `AStar` guidance was implemented and evaluated, then reverted by `pathfinding-algorithm-bakeoff/C041` because the first weighted-only gate preserved uniform control but reduced the widened weighted standing from `4/6` wins to `3/6`
  - `weighted-astar-plateau-run-guidance-v0`: plateau-run-gated weighted `AStar` guidance was implemented and evaluated, then reverted by `pathfinding-algorithm-bakeoff/C043` because the goal-cost plateau gate preserved uniform control but left both target weighted loss slices unresolved and regressed every weighted scenario versus the restored baseline
  - `weighted-astar-slack-churn-diagnostics-v0`: phase-aware weighted `AStar` diagnostics implemented and validated, proving that warehouse-like losses are dominated by post-goal work while comb and ridge remain control shapes
  - `weighted-astar-goal-bound-pruning-v0`: incumbent-bound weighted `AStar` follow-up was implemented and evaluated, then reverted by `pathfinding-algorithm-bakeoff/C046` because it reduced weighted visited nodes by only one node per slice while regressing runtime on every weighted benchmark and leaving the weighted standing unchanged at `4/6`
  - `weighted-astar-post-goal-ordering-diagnostics-v0`: goal-cost-band diagnostics implemented and validated, proving that the warehouse post-goal tail is overwhelmingly sub-incumbent rather than a goal-cost plateau problem
  - `weighted-astar-post-goal-regrowth-diagnostics-v0`: phase-local post-goal regrowth diagnostics implemented and validated, proving that warehouse generates substantial new accepted work after first goal discovery while comb and ridge remain near-zero controls
  - `weighted-astar-post-goal-regrowth-composition-diagnostics-v0`: post-goal regrowth composition diagnostics implemented and validated, proving that warehouse regrowth is mostly first-touch discovery rather than improvement churn
  - `weighted-astar-first-touch-regrowth-slack-diagnostics-v0`: first-touch post-goal slack diagnostics implemented and validated, proving that warehouse late first-touch discoveries are overwhelmingly positive-slack while comb and ridge remain zero or near-zero controls
  - `continuous-polygonal-foundation-v0`: bounded polygon-scene API/corpus/oracle foundation implemented and validated, including simple/disjoint obstacle validation, starter continuous fixtures, and deterministic oracle checks
  - `polygon-scene-pack-expansion-v0`: widened the deterministic continuous evaluator from three scenes to six exact human-auditable polygon scenes before direct algorithm work
  - `visibility-graph-v0`: first exact continuous comparator for sparse static polygon scenes on the current polygon-scene contract
  - `topological-fracture-search-v0`: first bounded TFS descendant implemented and validated on the existing continuous polygon-scene contract, matching `VisibilityGraph` across the widened six-scene pack
  - `continuous-algorithm-comparison-benchmark-v0`: first canonical benchmark/report wave for `VisibilityGraph` versus `TopologicalFractureSearch` implemented on the polygon-scene pack, with continuous JSON artifacts plus a canonical pairwise comparison summary
  - `continuous-shortest-path-map-v0`: first repeated-query exact polygonal family implemented and validated on the current raw polygon-scene contract, including pack-wide oracle parity plus an explicit multi-goal reuse case
  - `navmesh-foundation-v0`: deterministic manual navmesh substrate implemented and validated, including convex-cell validation, starter fixture loading, point placement, and disconnected-region query semantics
  - `navmesh-exact-search-contract-v0`: reusable exact navmesh search contract and starter exact navmesh oracle surface implemented and validated before the first navmesh algorithm packet
  - `polyanya-v0`: first bounded exact navmesh algorithm implemented and validated on the starter deterministic navmesh pack through the reusable navmesh exact-search contract
  - `navmesh-exact-mesh-adapter-v0`: reusable exact navmesh mesh-adapter extraction implemented and validated as the shared bridge between the manual navmesh contract and later exact or practical navmesh families
  - `benchmark-atlas-foundation-v0`: atlas ingestion/provenance, atlas-backed benchmark/report widening, and the first canonical atlas/navmesh benchmark artifacts implemented and validated
  - `grid-reachability-island-index-v0`: reusable connected-component reachability index implemented and validated as the shared disconnected-query short-circuit for the current 4-way grid lane
  - `any-angle-grid-foundation-v0`: dedicated any-angle grid contract plus `ThetaStar` implemented and validated on a distinct any-angle benchmark/report lane
  - `lazy-theta-star-v0`: first any-angle descendant implemented on the existing `AnyAnglePathfinder` contract with parity coverage and shared benchmark/report support
  - `practical-navmesh-foundation-v0`: shared corridor and funnel substrate implemented and validated as the first practical-navmesh foundation layer above the exact adapter
  - `dynamic-replanning-foundation-v0`: stateful grid replanning contract plus `LifelongPlanningAStar` implemented and validated with deterministic update-trace capture/report surfaces
  - `interpolated-replanning-foundation-v0`: sibling float/interpolated replanning contract, deterministic interpolated trace pack, and distinct interpolated capture/report surface implemented and validated before direct `FieldDStar` work
  - `field-d-star-v0`: first interpolated dynamic-replanning descendant implemented and validated on the landed interpolated replanning contract with shared trace-pack coverage and canonical interpolated capture/report output
  - `moving-goal-replanning-foundation-v0`: sibling mutable-goal operation implemented beside the fixed-goal interpolated replanning contract, with deterministic moving-goal trace/capture support for later descendants
  - `field-d-star-moving-goal-v0`: first moving-goal descendant implemented on the landed interpolated mutable-goal replanning contract with shared moving-goal trace coverage and canonical moving-goal capture/report output
  - `hierarchical-grid-foundation-v0`: preprocess/query grid hierarchy contract plus first `HPAStar` implemented and validated on atlas-backed larger-map evaluation
  - `d-star-lite-v0`: first dynamic-replanning descendant implemented on the existing `GridReplanner` contract with parity updates against the shared trace pack
  - `anya-v0`: third any-angle descendant implemented on the existing `AnyAnglePathfinder` contract with shared deterministic coverage and canonical benchmark/report capture
  - `tra-star-waypoint-database-fixed-admission-threshold-v0`: fixed admission threshold practical-navmesh descendant implemented on the landed prepared `TRA*` segmented cost-aware cache substrate with deterministic threshold coverage and canonical navmesh benchmark/report capture
  - `tra-star-waypoint-database-fixed-promotion-rule-v0`: fixed promotion rule practical-navmesh descendant implemented on the landed fixed-admission-threshold prepared `TRA*` waypoint cache substrate with deterministic promotion coverage and canonical navmesh benchmark/report capture
  - `tra-star-waypoint-database-fixed-demotion-rule-v0`: fixed demotion rule practical-navmesh descendant implemented on the landed fixed-promotion prepared `TRA*` waypoint cache substrate with deterministic protected-overflow coverage and canonical navmesh benchmark/report capture
  - `tra-star-waypoint-database-policy-profile-v1`: stable `V1` waypoint-cache policy-profile surface implemented on the landed fixed admission/promotion/demotion prepared `TRA*` cache stack with canonical navmesh benchmark/report capture
  - `solver-portfolio-api-v0`: thin user-facing recommendation facade implemented over the repo’s current best-current picks with public recommendation/status surfaces, example usage, and README integration
  - `solver-portfolio-integration-guide-v0`: canonical user-facing guide implemented for applying `SolverPortfolio` recommendations to Condor's split public APIs without widening the abstraction surface
  - `release-readiness-v0`: final release gate over the audit, curation, quickstart, benchmark scorecard, and stability matrix with docs, example, tests, and tracked artifact
- deferred specs:
  - (none)
  - ready specs:
    - `public-surface-audit-v0`: canonical audit of the current public crate,
      doc, example, and catalog surfaces for the new `public-readiness` pivot
    - `public-api-curation-v0`: curated external entrypoint map over the audited
      public surfaces
    - `quickstart-suite-v0`: canonical runnable onboarding suite for the curated
      public entrypoints
    - `benchmark-scorecard-v0`: public-facing benchmark/report coverage
      scorecard for the curated surface set
    - `stability-matrix-v0`: explicit readiness matrix over curated public
      surfaces plus supporting productization packets
- superseded specs:
  - `jump-point-search-v0`: broader ancestor spec that remains superseded for the current 4-way contract by the implemented `jump-point-search-cardinal-pruning-v0` packet
- likely next specs:
  - `public-surface-audit-v0`
  - `public-api-curation-v0`
  - `quickstart-suite-v0`
  - `benchmark-scorecard-v0`
  - `stability-matrix-v0`
  - `release-readiness-v0`

- 2026-03-17: Added the `public-readiness` pivot as a direct bounded
  productization branch above the landed solver-portfolio, discovery, and
  capture surfaces. The execution-ready spec order is
  `public-surface-audit-v0` -> `public-api-curation-v0` ->
  `quickstart-suite-v0` -> `benchmark-scorecard-v0` ->
  `stability-matrix-v0` -> `release-readiness-v0`.

- 2026-03-17: `public-surface-audit-v0` is now implemented and validated
  through `src/public_surface_audit.rs`,
  `examples/capture_public_surface_audit.rs`,
  `tests/public_surface_audit_v0.rs`,
  `docs/public-surface-audit-v0.md`, and the canonical artifact
  `artifacts/catalogs/public-surface-audit-v0.json`.

- 2026-03-17: `public-api-curation-v0` is now implemented and validated through
  `docs/public-api-curation-v0.md`, the refreshed [`README.md`](README.md),
  and `tests/public_api_curation_v0.rs`. That doc captures the curated entrypoint
  map, the supporting discovery and capture surfaces, and the non-goals that
  preserve the split public API. The README now points to the curated map and
  the supporting solver-portfolio, discovery, and capture guidance. The test
  proves the curated exports remain reachable.

- 2026-03-17: `quickstart-suite-v0` is now implemented and validated through
  `docs/quickstart-suite-v0.md`, the new [`examples/quickstart_suite.rs`](examples/quickstart_suite.rs)
  onboarding runner, and `tests/quickstart_suite_v0.rs`. The doc narrates the
  curated quickstart track order, the README now links to it, and the example
  prints each step so you can verify grid, polygonal, repeated polygon, and
  navmesh usage before diving deeper.

- 2026-03-17: `benchmark-scorecard-v0` is now implemented and validated through
  `docs/benchmark-scorecard-v0.md`, `examples/capture_benchmark_scorecard.rs`,
  `tests/benchmark_scorecard_v0.rs`, and the exported artifact
  `artifacts/catalogs/benchmark-scorecard-v0.json`. The scorecard makes every
  curated surface's coverage status explicit, including the repeated polygon
  gap, and the readme now points to it before the stability matrix work.

- 2026-03-17: `stability-matrix-v0` is now implemented and validated through
  `docs/stability-matrix-v0.md`, `examples/capture_stability_matrix.rs`,
  `tests/stability_matrix_v0.rs`, and `artifacts/catalogs/stability-matrix-v0.json`.
  The matrix clarifies stable, watch-only, and supporting surfaces while partnering
  with the benchmark scorecard to keep evidence explicit.

- 2026-03-17: `release-readiness-v0` is now implemented and validated through
  `docs/release-readiness-v0.md`, `examples/capture_release_readiness.rs`,
  `tests/release_readiness_v0.rs`, and `artifacts/catalogs/release-readiness-v0.json`.
- 2026-03-17: The `public-readiness` chain is complete; wait for the next loop
  rerank or research-driven packet before selecting a follow-on target.


- 2026-03-15: Added `channel-search-v0` as the bounded descendant of the deferred `channel-search-family-v0` branch. Scope is limited to static-navmesh, single-shot `Channel Search`; `TA*` and `TRA*` remain deferred.

- 2026-03-15: Emitted `ta-star-v0` from `loops/ta-star-selection/` as the second pragmatic navmesh descendant after `channel-search-v0`. Scope is limited to query-local repeated refinement with explicit deferrals for `TRA*`, preprocessing-heavy acceleration, and family rebundling.
- 2026-03-15: Emitted `prepared-navmesh-foundation-v0` from `loops/prepared-navmesh-selection/` as the next bounded substrate packet after `ta-star-v0`. Scope is limited to a reusable builder/prepared navmesh control surface; direct `TRA*` and descendant-specific preprocessing policy remain deferred.
- 2026-03-15: Emitted `tra-star-v0` from `loops/tra-star-selection/` as the first preprocessing-aware pragmatic-navmesh descendant above `prepared-navmesh-foundation-v0`. Scope is limited to one bounded prepared `TRA*` strategy with family rebundling and unrelated preprocessing-heavy policy choices deferred.

- 2026-03-15: Emitted `anya-v0` from `loops/grand-plan-integration/` as the next post-practical-navmesh descendant. Scope is limited to `Anya` on the existing `AnyAnglePathfinder` contract; `field-d-star-v0` and further pragmatic-navmesh family rebundling remain deferred.

- 2026-03-15: `anya-v0` is now implemented and validated through `src/algorithms/anya.rs`, the shared any-angle exports in `src/algorithms/mod.rs` and `src/lib.rs`, deterministic parity coverage in `tests/anya_v0.rs`, the widened any-angle capture surfaces in `examples/capture_benchmark_report.rs` and `benches/baseline.rs`, and the canonical artifact `artifacts/benchmark-reports/anya-any-angle-benchmark-pack-v0-alpha.json`.

- 2026-03-15: Emitted `tra-star-portal-transition-cache-v0` from `loops/post-tra-star-selection/` as one concrete post-`tra-star-v0` practical-navmesh descendant. Scope is limited to one prepared `TRA*` portal-transition cache strategy that reuses landed prepared-navmesh and current navmesh benchmark/report surfaces; waypoint-database, mesh-repartitioning, broader cache-family packets, and family rebundling stay deferred.
- 2026-03-15: Emitted `tra-star-waypoint-database-static-v0` from `loops/waypoint-database-selection/` as the next concrete reuse-first post-cache practical-navmesh descendant. Scope is limited to one static prepared `TRA*` waypoint-database construction policy with rebuild-only invalidation; lazy/adaptive waypoint-policy families, mesh-repartitioning, broader cache-family bundles, and family rebundling stay deferred.

- 2026-03-15: `tra-star-waypoint-database-static-v0` is now implemented and validated through `src/algorithms/tra_star.rs`, `src/lib.rs`, `tests/tra_star_waypoint_database_static_v0.rs`, the widened navmesh capture surfaces in `examples/capture_benchmark_report.rs` and `benches/baseline.rs`, and the packet ledger in `specs/tra-star-waypoint-database-static-v0/tasks.md`.

- 2026-03-15: `loops/grand-plan-integration/` `C006` reranked the post-waypoint baseline and closed `blocked` with no emitted spec. Leading next move is a short post-waypoint practical-navmesh narrowing loop to select one concrete descendant; `field-d-star-v0` remains deferred until a bounded float/interpolated widening packet is itself narrowed.

- 2026-03-15: `loops/post-waypoint-selection/` `C001` emitted `tra-star-waypoint-database-lazy-query-v0` as the next concrete post-waypoint practical-navmesh descendant. Scope is limited to query-local lazy waypoint insertion on landed prepared `TRA*` surfaces; adaptive/multi-tier waypoint policy families, hybrid bundles, mesh-repartitioning, and `field-d-star-v0` remain deferred.

- 2026-03-15: `tra-star-waypoint-database-lazy-query-v0` is now implemented and validated through `src/algorithms/tra_star.rs`, `src/lib.rs`, `tests/tra_star_waypoint_database_lazy_query_v0.rs`, and the widened navmesh capture/benchmark surfaces in `examples/capture_benchmark_report.rs` plus `benches/baseline.rs`.

- 2026-03-15: `loops/grand-plan-integration/` `C007` reranked after `tra-star-waypoint-database-lazy-query-v0` landed and closed `blocked`; no next packet is implementation-ready yet because one concrete post-lazy-query practical-navmesh descendant remains unselected, while `field-d-star-v0` remains deferred on bounded widening.

- 2026-03-15: `loops/post-lazy-waypoint-selection/` `C001` emitted `tra-star-waypoint-database-adaptive-lru-v0` as the next concrete post-lazy-query practical-navmesh descendant. Scope is limited to fixed-capacity single-tier LRU waypoint retention on landed prepared `TRA*` surfaces; multi-tier/scored waypoint policy families, hybrid bundles, mesh-repartitioning, and `field-d-star-v0` remain deferred.

- 2026-03-15: `tra-star-waypoint-database-adaptive-lru-v0` is now implemented and validated through `src/algorithms/tra_star.rs`, `src/lib.rs`, `tests/tra_star_waypoint_database_adaptive_lru_v0.rs`, and the widened navmesh capture/benchmark surfaces in `examples/capture_benchmark_report.rs` plus `benches/baseline.rs`.

- 2026-03-15: `loops/grand-plan-integration/` `C008` reranked after
  `tra-star-waypoint-database-adaptive-lru-v0` landed and closed `blocked`;
  no implementation-ready next packet is emitted yet because one concrete
  post-adaptive-LRU practical-navmesh descendant remains unselected, while
  `field-d-star-v0` remains deferred behind bounded float/interpolated
  widening.

- 2026-03-15: `tra-star-waypoint-database-two-tier-lru-v0` is now implemented
  and validated through `src/algorithms/tra_star.rs`, `src/lib.rs`,
  `tests/tra_star_waypoint_database_two_tier_lru_v0.rs`,
  `examples/capture_benchmark_report.rs`, and `benches/baseline.rs`.

- 2026-03-15: next honest control-plane move after the two-tier-LRU landing is
  to rerun `loops/grand-plan-integration/` for one fresh cross-lane rerank
  from the post-two-tier practical-navmesh baseline.

- 2026-03-15: `loops/grand-plan-integration/` `C009` reranked after
  `tra-star-waypoint-database-two-tier-lru-v0` landed and closed `blocked`;
  no implementation-ready next packet is emitted yet because one concrete
  post-two-tier-LRU practical-navmesh descendant remains unselected, while
  `field-d-star-v0` remains deferred behind bounded float/interpolated
  widening.

- 2026-03-15: `loops/post-adaptive-lru-selection/` `C001` emitted `tra-star-waypoint-database-two-tier-lru-v0` as the next concrete post-adaptive-LRU practical-navmesh descendant. Scope is limited to one fixed-capacity two-tier segmented-LRU waypoint retention policy on landed prepared `TRA*` surfaces; scored eviction families, broader multi-tier policy variants, hybrid bundles, mesh-repartitioning, and `field-d-star-v0` remain deferred.

- 2026-03-15: `loops/post-two-tier-lru-selection/` `C001` emitted `tra-star-waypoint-database-cost-aware-eviction-v0` as the next concrete post-two-tier-LRU practical-navmesh descendant. Scope is limited to one deterministic fixed-formula cost-aware waypoint eviction policy on landed prepared `TRA*` surfaces; broader scored-policy families, broader multi-tier families, hybrid bundles, mesh-repartitioning, and `field-d-star-v0` remain deferred.

- 2026-03-15: `tra-star-waypoint-database-cost-aware-eviction-v0` is now
  implemented and validated through `src/algorithms/tra_star.rs`, `src/lib.rs`,
  `tests/tra_star_waypoint_database_cost_aware_eviction_v0.rs`,
  `examples/capture_benchmark_report.rs`, and `benches/baseline.rs`.

- 2026-03-15: next honest control-plane move after the cost-aware eviction
  landing is to rerun `loops/grand-plan-integration/` for one fresh cross-lane
  rerank from the post-cost-aware practical-navmesh baseline.

- 2026-03-15: `loops/grand-plan-integration/` `C010` reranked after
  `tra-star-waypoint-database-cost-aware-eviction-v0` landed and closed
  `blocked`; no implementation-ready next packet is emitted because the
  practical-navmesh branch remains narrowed only to family-level post-cost-
  aware options, while `field-d-star-v0` remains deferred behind bounded
  float/interpolated widening.

- 2026-03-15: `loops/post-cost-aware-selection/` `C001` also closed `blocked`;
  no concrete post-cost-aware practical-navmesh descendant can be emitted
  honestly because the remaining repo-grounded options are still broader
  scored/cost-aware versus broader multi-tier waypoint-policy families.
- 2026-03-16: `loops/post-cost-aware-selection/` `C002` also closed `blocked`;
  the landed cost-aware eviction packet already absorbs the obvious
  segmented-plus-scored reuse-first slice, so the remaining practical-navmesh
  options are still broader policy families rather than one concrete
  descendant.
- 2026-03-16: `loops/post-cost-aware-selection/` `C004` emitted `tra-star-waypoint-database-fixed-admission-threshold-v0` as the next concrete post-cost-aware practical-navmesh descendant. Scope is limited to one fixed admission threshold on the landed segmented cost-aware cache shape for prepared `TRA*`; alternate threshold families, alternate scoring formulas, broader multi-tier families, hybrid bundles, mesh-repartitioning, and replanning rebundling remain deferred.

- 2026-03-16: `tra-star-waypoint-database-fixed-admission-threshold-v0` is now implemented and validated through `src/algorithms/tra_star.rs`, `src/lib.rs`, `tests/tra_star_waypoint_database_fixed_admission_threshold_v0.rs`, `examples/capture_benchmark_report.rs`, `benches/baseline.rs`, and the canonical artifact `artifacts/benchmark-reports/tra-star-waypoint-database-fixed-admission-threshold-navmesh-benchmark-pack-v0-alpha.json`.

- 2026-03-16: `loops/grand-plan-integration/` `C020` reranked after `tra-star-waypoint-database-fixed-admission-threshold-v0` landed and closed `blocked`; no implementation-ready next packet is emitted because practical-navmesh still remains narrowed only to broader post-threshold family buckets while replanning still has only broader rebundling.

- 2026-03-16: `loops/post-fixed-admission-threshold-selection/` `C001` emitted `tra-star-waypoint-database-fixed-promotion-rule-v0` as the next concrete post-threshold practical-navmesh descendant. Scope is limited to one fixed promotion rule on the landed thresholded segmented cost-aware cache shape for prepared `TRA*`; alternate promotion families, alternate admission families, alternate scoring formulas, broader multi-tier families, hybrid bundles, mesh-repartitioning, and replanning rebundling remain deferred.

- 2026-03-16: `tra-star-waypoint-database-fixed-promotion-rule-v0` is now implemented and validated through `src/algorithms/tra_star.rs`, `src/lib.rs`, `tests/tra_star_waypoint_database_fixed_promotion_rule_v0.rs`, `examples/capture_benchmark_report.rs`, `benches/baseline.rs`, and the canonical artifact `artifacts/benchmark-reports/tra-star-waypoint-database-fixed-promotion-rule-navmesh-benchmark-pack-v0-alpha.json`.

- 2026-03-16: `loops/grand-plan-integration/` `C021` reranked after `tra-star-waypoint-database-fixed-promotion-rule-v0` landed and closed `blocked`; no implementation-ready next packet is emitted because practical-navmesh still remains narrowed only to broader post-promotion family buckets while replanning still has only broader rebundling.

- 2026-03-16: `loops/post-fixed-promotion-selection/` `C001` emitted `tra-star-waypoint-database-fixed-demotion-rule-v0` as the next concrete post-promotion practical-navmesh descendant. Scope is limited to one fixed direct-eviction demotion rule on the landed thresholded promoted segmented cost-aware cache shape for prepared `TRA*`; alternate demotion families, alternate promotion families, alternate admission families, alternate scoring formulas, broader multi-tier families, hybrid bundles, mesh-repartitioning, and replanning rebundling remain deferred.

- 2026-03-16: `tra-star-waypoint-database-fixed-demotion-rule-v0` is now implemented and validated through `src/algorithms/tra_star.rs`, `src/lib.rs`, `tests/tra_star_waypoint_database_fixed_demotion_rule_v0.rs`, `examples/capture_benchmark_report.rs`, `benches/baseline.rs`, and the canonical artifact `artifacts/benchmark-reports/tra-star-waypoint-database-fixed-demotion-rule-navmesh-benchmark-pack-v0-alpha.json`.

- 2026-03-16: `loops/grand-plan-integration/` `C022` reranked after `tra-star-waypoint-database-fixed-demotion-rule-v0` landed and closed `blocked`; no implementation-ready next packet is emitted because practical-navmesh still remains narrowed only to broader post-demotion family buckets while replanning still has only broader rebundling.
- 2026-03-16: `tra-star-waypoint-database-policy-profile-v1` is now implemented and validated through `src/algorithms/tra_star.rs`, `src/lib.rs`, `tests/tra_star_waypoint_database_policy_profile_v1.rs`, `examples/capture_benchmark_report.rs`, `benches/baseline.rs`, and the canonical artifact `artifacts/benchmark-reports/tra-star-waypoint-database-policy-profile-v1-navmesh-benchmark-pack-v0-alpha.json`.
- 2026-03-16: `loops/grand-plan-integration/` `C024` reranked after `tra-star-waypoint-database-policy-profile-v1` landed and closed `blocked`; no implementation-ready next packet is emitted because practical-navmesh still remains narrowed only to broader post-policy-profile family buckets while replanning still remains narrowed only to broader post-helper rebundling families.
- 2026-03-16: `solver-portfolio-api-v0` is now implemented and validated through `src/solver_portfolio.rs`, `src/lib.rs`, `tests/solver_portfolio_api_v0.rs`, `examples/solver_portfolio_api.rs`, and `README.md`.
- 2026-03-16: `loops/grand-plan-integration/` `C025` reranked after `solver-portfolio-api-v0` landed and closed `blocked`; no implementation-ready next packet is emitted because the productization pivot consumed the one concrete user-facing recommendation packet while the remaining practical-navmesh, replanning, and broader productization follow-ons still remain family-level.
- 2026-03-16: `loops/grand-plan-integration/` `C026` reranked from the latest post-productization baseline and emitted `solver-portfolio-integration-guide-v0` as the next bounded packet. Scope is limited to a canonical user-facing guide for applying `SolverPortfolio` recommendations to the current split public APIs; runtime auto-dispatch, new abstraction layers, algorithm changes, and family-level algorithm-roadmap work remain deferred.
- 2026-03-16: `solver-portfolio-integration-guide-v0` is now implemented and validated through `docs/solver-portfolio-integration-guide-v0.md`, `examples/solver_portfolio_integration_guide.rs`, `README.md`, and `specs/solver-portfolio-integration-guide-v0/tasks.md`.
- 2026-03-16: `loops/grand-plan-integration/` `C027` reranked after `solver-portfolio-integration-guide-v0` landed and closed `blocked`; no implementation-ready next packet is emitted because practical-navmesh, replanning, and broader productization follow-ons still remain family-level.
- 2026-03-16: `loops/grand-plan-integration/` `C028` reranked from the latest post-integration-guide baseline and closed `blocked`; no implementation-ready next packet is emitted because broad re-evaluation still leaves only family-level practical-navmesh, replanning, and ecosystem/productization follow-ons rather than one concrete bounded packet.
- 2026-03-16: `solver-portfolio-catalog-v0` is now implemented and validated through `src/solver_portfolio.rs`, `tests/solver_portfolio_catalog_v0.rs`, `examples/solver_portfolio_catalog.rs`, `examples/solver_portfolio_integration_guide.rs`, `docs/solver-portfolio-integration-guide-v0.md`, `README.md`, and `specs/solver-portfolio-catalog-v0/tasks.md`.
- 2026-03-16: `loops/grand-plan-integration/` `C029` reranked after `solver-portfolio-catalog-v0` landed and closed `blocked`; practical-navmesh, replanning, and broader ecosystem/productization follow-ons still remain family-level and no further implementation-ready packet is emitted.

- 2026-03-15: `loops/field-d-star-surface-selection/` `C001` emitted
  `interpolated-replanning-foundation-v0` as the bounded widening packet
  required before `field-d-star-v0`. Scope is limited to a sibling
  float/interpolated replanning contract plus deterministic trace/report
  substrate; direct `FieldDStar`, moving-goal variants, and broader replanning
  rebundling remain deferred.

- 2026-03-15: `interpolated-replanning-foundation-v0` is now implemented and
  validated through `src/replanning.rs`, `src/lib.rs`,
  `fixtures/interpolated_replan_trace_pack_v0.toml`,
  `examples/capture_replan_report.rs`,
  `tests/interpolated_replanning_foundation_v0.rs`, and
  `docs/correctness-oracle-v0.md`.

- 2026-03-15: `loops/grand-plan-integration/` `C011` reranked after
  `interpolated-replanning-foundation-v0` landed and emitted
  `field-d-star-v0` as the next bounded replanning descendant. The
  post-cost-aware practical-navmesh lane remains parked until one concrete
  descendant can be emitted honestly.

- 2026-03-16: `field-d-star-v0` is now implemented and validated through
  `src/algorithms/field_d_star.rs`, `src/algorithms/mod.rs`, `src/lib.rs`,
  `tests/field_d_star_v0.rs`,
  `examples/capture_replan_report.rs`,
  `docs/benchmark-harness-v0.md`, and the canonical artifact
  `artifacts/benchmark-reports/field-d-star-interpolated-replan-trace-pack-v0-alpha.json`.

- 2026-03-16: `loops/grand-plan-integration/` `C012` reranked after
  `field-d-star-v0` landed and closed `blocked`; no implementation-ready next
  packet is emitted because both the post-`FieldDStar` replanning branch and
  the parked post-cost-aware practical-navmesh branch remain narrowed only to
  family-level buckets.

- 2026-03-16: `loops/post-field-d-star-selection/` `C001` also closed
  `blocked`; no concrete replanning follow-on can be emitted honestly because
  the remaining repo-grounded options are moving-goal, partial-path, and
  rebundling families rather than one bounded descendant.

- 2026-03-16: `loops/post-field-d-star-selection/` `C002` emitted
  `moving-goal-replanning-foundation-v0` as the bounded goal-update contract
  packet on the landed interpolated replanning lane. Scope is limited to
  explicit mutable-goal semantics plus deterministic moving-goal trace/report
  substrate; direct moving-goal `FieldDStar`, mutable-start policy,
  partial-path/fallback work, and broader replanning rebundling remain
  deferred.
- 2026-03-16: `loops/grand-plan-integration/` `C013` emitted
  `field-d-star-moving-goal-v0` as the first direct descendant on the landed
  mutable-goal interpolated replanning lane. Scope is limited to moving-goal
  `FieldDStar` on the existing mutable-goal surface; mutable-start policy,
  partial-path/fallback work, broader replanning rebundling, and broader
  post-cost-aware practical-navmesh families remain deferred.
- 2026-03-16: `field-d-star-moving-goal-v0` is now implemented and validated
  through `src/algorithms/field_d_star.rs`, the moving-goal coverage in
  `tests/field_d_star_moving_goal_v0.rs`, the widened moving-goal capture
  surface in `examples/capture_replan_report.rs`, the benchmark-harness note
  in `docs/benchmark-harness-v0.md`, and the canonical artifact
  `artifacts/benchmark-reports/field-d-star-moving-goal-interpolated-moving-goal-replan-trace-pack-v0-alpha.json`.
- 2026-03-16: `loops/grand-plan-integration/` `C014` reranked after
  `field-d-star-moving-goal-v0` landed and closed `blocked`; no
  implementation-ready next packet is emitted because partial-path or fallback
  replanning still needs a broader return-surface decision and the parked
  post-cost-aware practical-navmesh branch still remains narrowed only to
  broader scored/cost-aware versus broader multi-tier families.
- 2026-03-16: `loops/grand-plan-integration/` `C015` forced the next narrowing
  decision to partial-path or fallback replanning versus post-cost-aware
  practical-navmesh and still closed `blocked`; neither branch emitted a spec
  because the replanning side still lacks one concrete return-surface packet
  boundary and the practical-navmesh side still lacks one concrete
  post-cost-aware descendant.
- 2026-03-16: `loops/partial-path-return-surface-selection/` `C001` opened the
  dedicated replanning return-surface lane and still closed `blocked`; no spec
  was emitted because the repo still does not define whether partial-path and
  fallback are one packet or two, how the new return surface coexists with the
  fixed-goal and mutable-goal interpolated lanes, or whether the current
  capture/report surface remains shared.
- 2026-03-16: `loops/partial-path-return-surface-selection/` `C002` emitted
  `partial-path-replanning-foundation-v0` as the smallest reuse-first
  partial-path packet on the interpolated lane; fallback remained deferred.
- 2026-03-16: `partial-path-replanning-foundation-v0` is now implemented and
  validated through `src/replanning.rs`, `src/lib.rs`,
  `fixtures/interpolated_partial_path_replan_trace_pack_v0.toml`,
  `tests/partial_path_replanning_foundation_v0.rs`,
  `examples/capture_replan_report.rs`,
  `docs/benchmark-harness-v0.md`, and the canonical artifact
  `artifacts/benchmark-reports/partial-path-foundation-interpolated-partial-path-replan-trace-pack-v0-alpha.json`.
- 2026-03-16: `loops/grand-plan-integration/` `C016` reranked after
  `partial-path-replanning-foundation-v0` landed and emitted
  `field-d-star-partial-path-v0` as the next bounded descendant. Fallback
  return-surface work and post-cost-aware practical-navmesh remain deferred.
- 2026-03-16: `field-d-star-partial-path-v0` is now implemented and validated
  through `src/algorithms/field_d_star.rs`,
  `tests/field_d_star_partial_path_v0.rs`,
  `examples/capture_replan_report.rs`,
  `docs/benchmark-harness-v0.md`, and the canonical artifact
  `artifacts/benchmark-reports/field-d-star-partial-path-interpolated-partial-path-replan-trace-pack-v0-alpha.json`.
- 2026-03-16: `loops/grand-plan-integration/` `C017` reranked after
  `field-d-star-partial-path-v0` landed and closed `blocked`; no next packet
  is implementation-ready because fallback still needs a broader return-
  surface decision and the parked post-cost-aware practical-navmesh branch
  still remains narrowed only to broader scored/cost-aware versus broader
  multi-tier families.
- 2026-03-16: `loops/fallback-return-surface-selection/` `C001` emitted
  `fallback-replanning-foundation-v0` as the smallest reuse-first fallback
  packet on the interpolated lane; the concrete split is the degenerate
  start-only unreachable witness while direct descendant fallback behavior
  remained deferred.
- 2026-03-16: `fallback-replanning-foundation-v0` is now implemented and
  validated through `src/replanning.rs`, `src/lib.rs`,
  `fixtures/interpolated_fallback_replan_trace_pack_v0.toml`,
  `tests/fallback_replanning_foundation_v0.rs`,
  `examples/capture_replan_report.rs`,
  `docs/benchmark-harness-v0.md`, and the canonical artifact
  `artifacts/benchmark-reports/fallback-foundation-interpolated-fallback-replan-trace-pack-v0-alpha.json`.
- 2026-03-16: `loops/grand-plan-integration/` `C018` reranked after
  `fallback-replanning-foundation-v0` landed and emitted
  `field-d-star-fallback-v0` as the next bounded descendant. The
  post-cost-aware practical-navmesh branch remains deferred.
- 2026-03-16: `field-d-star-fallback-v0` is now implemented and validated
  through `src/algorithms/field_d_star.rs`,
  `tests/field_d_star_fallback_v0.rs`,
  `examples/capture_replan_report.rs`,
  `docs/benchmark-harness-v0.md`, and the canonical artifact
  `artifacts/benchmark-reports/field-d-star-fallback-interpolated-fallback-replan-trace-pack-v0-alpha.json`.
- 2026-03-16: `loops/grand-plan-integration/` `C019` reranked after
  `field-d-star-fallback-v0` landed and closed `blocked`; no next packet is
  implementation-ready because the remaining practical-navmesh branch still
  remains narrowed only to broader scored/cost-aware versus broader multi-tier
  families and the remaining replanning rebundling work is still family-level.

- `interpolated-replanning-shared-result-surface-v0`: shared helper/result
  surface for interpolated replanning now centralizes found/partial/fallback
  path-bearing outcome access across fixed-goal and moving-goal lanes without
  changing search semantics
- 2026-03-16: `solver-portfolio-catalog-export-v0` is now implemented and validated through `src/solver_portfolio.rs`, `examples/capture_solver_portfolio_catalog.rs`, `tests/solver_portfolio_catalog_export_v0.rs`, `docs/solver-portfolio-catalog-export-v0.md`, the canonical artifact `artifacts/solver-portfolios/solver-portfolio-catalog-v0.json`, and `specs/solver-portfolio-catalog-export-v0/tasks.md`.
- 2026-03-16: `loops/grand-plan-integration/` `C030` reranked after `solver-portfolio-catalog-export-v0` landed and closed `blocked`; practical-navmesh, replanning, and broader ecosystem/productization follow-ons still remain family-level and no further implementation-ready packet is emitted.
- 2026-03-16: `interpolated-replanning-capture-catalog-v0` is now implemented and validated through `src/replanning_capture_catalog.rs`, `src/lib.rs`, `examples/capture_interpolated_replanning_capture_catalog.rs`, `tests/interpolated_replanning_capture_catalog_v0.rs`, `docs/interpolated-replanning-capture-catalog-v0.md`, `README.md`, the canonical artifact `artifacts/replanning/interpolated-replanning-capture-catalog-v0.json`, and `specs/interpolated-replanning-capture-catalog-v0/tasks.md`.
- 2026-03-16: `loops/grand-plan-integration/` `C031` reranked after `interpolated-replanning-capture-catalog-v0` landed and closed `blocked`; practical-navmesh, replanning, and broader ecosystem/productization follow-ons still remain family-level and no further implementation-ready packet is emitted.
- 2026-03-16: `consumer-surface-index-v0` is now implemented and validated through `src/consumer_surface_index.rs`, `src/lib.rs`, `examples/capture_consumer_surface_index.rs`, `tests/consumer_surface_index_v0.rs`, `docs/consumer-surface-index-v0.md`, `README.md`, canonical artifact `artifacts/catalogs/consumer-surface-index-v0.json`, and `specs/consumer-surface-index-v0/tasks.md`.
- 2026-03-16: `loops/grand-plan-integration/` `C032` reranked after `consumer-surface-index-v0` landed and closed `blocked`; `practical-navmesh`, `replanning`, and broader `ecosystem/productization` follow-ons still remain family-level and no further implementation-ready packet is emitted.

- 2026-03-17: Emitted the next post-`public-readiness` future-wave branch as a
  concrete ordered spec chain:
  - `07-community-benchmark-atlas-v0`: widen Condor's benchmark identity
    through community datasets such as Moving AI and cross-representation
    flagship sets such as Iron Harvest.
  - `08-condor-lab-tui-v0`: add one interactive terminal workspace for browsing
    current solver picks, fixtures, captures, and benchmark artifacts.
  - `09-preprocessed-grid-foundation-v0`: add the reusable static-grid
    preprocessing substrate for future subgoal, hierarchical, and database-
    backed solver families.
  - `10-mapf-foundation-v0`: add the first bounded multi-agent pathfinding
    problem-model, fixture, oracle, and benchmark substrate.
  - `11-dynamic-navmesh-update-foundation-v0`: add the mutable navmesh
    update/requery substrate for future dynamic and tactical navmesh routing.
  - `12-benchmark-progress-tracker-v0`: add one public progress-tracker surface
    over Condor's benchmark domains, standings, and open gaps.

- 2026-03-17: This future-wave chain is intentionally ordered above further
  practical-navmesh micro-policy descendants and further narrow replanning
  descendants. The repo's next high-value work is broader datasets, stronger
  interactive tooling, and new problem families, not more family-level
  narrowing inside already-exhausted branches.
