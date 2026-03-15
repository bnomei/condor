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
  - `practical-navmesh-foundation-v0`: shared corridor and funnel substrate implemented and validated as the first practical-navmesh foundation layer above the exact adapter
  - `dynamic-replanning-foundation-v0`: stateful grid replanning contract plus `LifelongPlanningAStar` implemented and validated with deterministic update-trace capture/report surfaces
  - `hierarchical-grid-foundation-v0`: preprocess/query grid hierarchy contract plus first `HPAStar` implemented and validated on atlas-backed larger-map evaluation
- deferred specs:
  - (none)
- ready specs:
  - (none; reopen `grand-plan-integration` for `C002` to emit the next bounded wave now that the post-adapter program is landed)
- superseded specs:
  - `jump-point-search-v0`: broader ancestor spec that remains superseded for the current 4-way contract by the implemented `jump-point-search-cardinal-pruning-v0` packet
- likely next specs:
  - `channel-search-family-v0`: pragmatic navmesh tradeoff family candidate now that the reusable exact navmesh mesh-adapter surface and shared corridor/funnel substrate both exist
  - `d-star-lite-v0`: dynamic replanning follow-on candidate now that the shared stateful replanning contract exists
  - `lazy-theta-star-v0`: any-angle follow-on candidate now that the shared any-angle grid contract exists
