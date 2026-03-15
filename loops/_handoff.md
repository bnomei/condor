# Loop handoff

Last updated: 2026-03-15T11:55:42Z

## Current focus
- `grand-plan-integration`: `C001` closed the Tavily-backed roadmap packet, and the emitted post-adapter wave is now implemented and validated on `main`: `navmesh-exact-mesh-adapter-v0`, `benchmark-atlas-foundation-v0`, `grid-reachability-island-index-v0`, `any-angle-grid-foundation-v0`, `practical-navmesh-foundation-v0`, `dynamic-replanning-foundation-v0`, and `hierarchical-grid-foundation-v0`. The next control-plane step is `grand-plan-integration/C002` to rerank the next bounded wave from the updated baseline.
- `pathfinding-algorithm-bakeoff`: `C071` closes `continuous-algorithm-comparison-benchmark-v0`, `C072` emits `continuous-shortest-path-map-v0`, `C073` keeps that packet after opening the repeated-query exact lane on the raw polygon-scene contract, `C074` emits `navmesh-foundation-v0`, `C075` keeps that packet after landing the deterministic manual navmesh substrate, `C076` emits `navmesh-exact-search-contract-v0`, `C077` emits `polyanya-v0`, and `C078` keeps that first exact navmesh algorithm wave; the emitted `C079` mesh-adapter checkpoint and its follow-on post-adapter program wave are now landed on `main`, so the next loop step is a fresh selection cycle rather than replaying the old emitted queue
- `correctness-oracle-matrix`: `C004` closes `uniform-benchmark-correctness-fixture-pack-v0`, so both frozen benchmark packs now have manifest-backed smoke correctness while the toy fixtures keep the no-path surfaces
- `benchmark-harness-foundation`: `C006` closes the same-algorithm candidate-wave packet, so the harness now has pairwise, portfolio, and incumbent-versus-candidate reporting surfaces on the current report schema
- `map-corpus-excavation`: `C003` is still the latest closed corpus cycle, and its emitted packet `weighted-benchmark-pack-expansion-v0` is now implemented; the corpus lane should reopen only if the weighted evaluator needs further breadth
- Execution mode: adaptive

## Reservations
- (none)

## Active loops
- `map-corpus-excavation`: ready; `C001` through `C003` are closed, `weighted-benchmark-pack-expansion-v0` is implemented, and the next cycle should reopen only if the weighted evaluator still lacks breadth after the widened six-scenario pack
- `correctness-oracle-matrix`: ready; `C001` through `C004` are closed, both frozen benchmark packs now have manifest-backed smoke correctness, and the next cycle is optional until a new problem model, fixture schema, or deeper oracle surface becomes real
- `pathfinding-algorithm-bakeoff`: ready; `C057` through `C079` are closed, the weighted grid lane is parked honestly in selection mode, the continuous polygon-scene foundation and six-scene evaluator are implemented, the first exact continuous pair is benchmarked canonically, the repeated-query exact lane is open, the deterministic manual navmesh substrate is implemented, the reusable exact navmesh evaluator is implemented, the first exact navmesh algorithm wave is kept, and the next cycle should rerank from the updated exact/practical/any-angle/replanning/hierarchy baseline instead of replaying `navmesh-exact-mesh-adapter-v0`
- `benchmark-harness-foundation`: ready; `C001` through `C006` are closed, pairwise/portfolio/candidate-wave reporting are canonical, and the next cycle is optional until another reporting bottleneck is real
- `grand-plan-integration`: ready; `C001` is closed, `docs/grand-plan-v0.md` is the completed roadmap baseline for the now-landed post-adapter wave, and the next cycle should rerank the next bounded wave from current repo state

## Blockers
- (none)

## Next ready loops
- `grand-plan-integration`
- `pathfinding-algorithm-bakeoff`
- `map-corpus-excavation`
- `correctness-oracle-matrix`
- `benchmark-harness-foundation`

## Notes
- `docs/pathfinding-benchmark-engine-overview.md` remains the ideation note.
- `docs/pathfinding-program.md` is the live program-level coordination document.
- `docs/grand-plan-v0.md` is the completed post-adapter roadmap note and should
  be treated as the historical basis for the now-landed seven-packet wave;
  reopen `grand-plan-integration` for the next bounded roadmap decision.
- `docs/exp-algo.md` is the current research intake for Topological Fracture Search and should be treated as a deferred continuous-polygonal branch, not as a ready grid-algorithm packet.
- `docs/continuous-competitor-portfolio-v0.md` is the current Tavily-backed continuous algorithm portfolio note and should be treated as the staged comparator slate for the polygonal lane.
- `docs/map-corpus-v0.md` is the first concrete loop artifact and should be treated as the current corpus baseline.
- `docs/weighted-corpus-v0.md` is the weighted-corpus follow-up artifact and should be treated as the current weighted starter shortlist for future corpus expansion work.
- `docs/correctness-oracle-v0.md` is the current correctness baseline for all future algorithm and benchmark work.
- `docs/benchmark-harness-v0.md` is the current benchmark baseline and includes the bootstrap Criterion measurement for `bfs/128x128-gap-wall`.
- `fixtures/benchmark_scenario_pack_v0.toml` is the current manifest-backed scenario pack baseline for benchmark work.
- `loops/pathfinding-algorithm-bakeoff/artifacts/C002-bfs-baseline-v0.md` is the first manifest-backed BFS comparison artifact and should be treated as the current bakeoff baseline.
- `artifacts/benchmark-reports/bfs-scenario-pack-v0-alpha.json` is the first canonical machine-readable benchmark artifact and should be treated as the current report baseline for future algorithm comparisons.
- `src/algorithms/astar.rs` is the first alternate algorithm implementation and is validated through the shared correctness fixture pack.
- `artifacts/benchmark-reports/astar-scenario-pack-v0-alpha.json` is the first canonical A* report artifact on the same frozen pack and schema.
- `artifacts/benchmark-reports/bidirectional-bfs-scenario-pack-v0-alpha.json` is the canonical bidirectional-BFS report artifact on the same frozen pack and schema.
- `artifacts/benchmark-reports/jump-point-search-scenario-pack-v0-alpha.json` is the canonical JumpPointSearch report artifact on the same frozen pack and schema.
- `loops/pathfinding-algorithm-bakeoff/artifacts/C004-bfs-vs-astar-v0.md` is the first direct comparison summary and points to A* tuning as the next loop target.
- `loops/pathfinding-algorithm-bakeoff/artifacts/C005-astar-tiebreak-keep.md` captures the kept A* tie-break experiment and narrows the next loop to `corpus-rooms-84x60`.
- `loops/pathfinding-algorithm-bakeoff/artifacts/C006-astar-neighbor-order-keep.md` captures the kept neighbor-order experiment and narrows the next loop to equal-`f` comparator behavior.
- `loops/pathfinding-algorithm-bakeoff/artifacts/C007-astar-tiebreak-revert.md` captures the reverted equal-`f` experiment and points the next loop at frontier instrumentation.
- `loops/pathfinding-algorithm-bakeoff/artifacts/C008-astar-frontier-diagnostics-keep.md` captures the kept diagnostics packet and shows that rooms has materially more stale-pop churn than the warehouse control.
- `loops/pathfinding-algorithm-bakeoff/artifacts/C009-indexed-frontier-revert.md` captures the reverted indexed-frontier packet and shows that churn removal alone is not enough to beat the kept `C006` state.
- `loops/pathfinding-algorithm-bakeoff/artifacts/C010-equal-f-plateau-diagnostics-keep.md` captures the kept plateau packet and shows that equal-`f` plateau presence alone is not the rooms failure mode.
- `loops/pathfinding-algorithm-bakeoff/artifacts/C011-heuristic-slack-bands-keep.md` captures the kept slack-band packet and shows that the warehouse control is exact-heuristic while rooms is overwhelmingly high-slack.
- `loops/pathfinding-algorithm-bakeoff/artifacts/C012-bidirectional-bfs-first-wave-keep.md` captures the first three-algorithm wave and shows that `BidirectionalBfs` is worth keeping as a portfolio baseline, but not as the new default.
- `loops/pathfinding-algorithm-bakeoff/artifacts/C013-next-grid-candidate-selection-keep.md` captures the post-`C012` candidate selection cycle and emits `jump-point-search-v0`.
- `loops/pathfinding-algorithm-bakeoff/artifacts/C014-4-connected-symmetry-reduction-spec-keep.md` captures the primary-source feasibility refinement and emits `rectangular-symmetry-reduction-v0` as the preferred next packet for the current 4-connected rooms/corridors contract.
- `loops/pathfinding-algorithm-bakeoff/artifacts/C015-rectangular-symmetry-reduction-first-wave-keep.md` captures the first implementation wave and shows that the current RSR search shape is promising, but runtime is dominated by implementation overhead.
- `loops/pathfinding-algorithm-bakeoff/artifacts/C016-rectangular-symmetry-reduction-hotpath-keep.md` captures the kept hot-path refactor wave and shows that RSR now wins the rooms slice while `AStar` remains the fastest general default.
- `loops/pathfinding-algorithm-bakeoff/artifacts/C017-rectangular-symmetry-reduction-eager-materialization-revert.md` captures the reverted eager materialization packet and shows that full reduced-graph precompute overpays badly on the frozen pack.
- `loops/pathfinding-algorithm-bakeoff/artifacts/C018-rectangular-symmetry-reduction-manual-cardinal-keep.md` captures the kept manual cardinal-successor cleanup and shows that RSR still holds specialist wins while the materialization packet stays open.
- `loops/pathfinding-algorithm-bakeoff/artifacts/C019-rectangular-symmetry-reduction-row-run-cache-revert.md` captures the reverted decomposition row-run cache packet and rules out broader decomposition-side precompute as the next move.
- `loops/pathfinding-algorithm-bakeoff/artifacts/C020-rectangular-symmetry-reduction-direct-edge-emission-revert.md` captures the reverted wider room-edge direct-index packet and shows that improving some slices is not enough if the rooms specialist slice collapses.
- `loops/pathfinding-algorithm-bakeoff/artifacts/C021-rectangular-symmetry-reduction-macro-edge-only-revert.md` captures the reverted macro-edge-only packet and rules out emitter-level direct-index rewrites as a sufficient next packet for RSR.
- `loops/pathfinding-algorithm-bakeoff/artifacts/C022-rectangular-symmetry-reduction-touched-room-materialization-revert.md` captures the reverted lazy touched-room materialization packet and rules out a broader class of room-side materialization.
- `loops/pathfinding-algorithm-bakeoff/artifacts/C023-rectangular-symmetry-reduction-endpoint-adapters-keep.md` captures the kept query-local inserted-endpoint adapter packet and refreshes the four-algorithm comparison artifacts on the shared `v0` pack.
- `loops/pathfinding-algorithm-bakeoff/artifacts/C024-next-algorithm-family-selection-keep.md` captures the post-`C023` next-family selection cycle and emits `jump-point-search-cardinal-pruning-v0`.
- `loops/pathfinding-algorithm-bakeoff/artifacts/C025-jump-point-search-first-wave-keep.md` captures the first JPS implementation wave and shows that it is worth keeping as a measured baseline, with `corpus-rooms-84x60` left as the dominant weakness.
- `loops/pathfinding-algorithm-bakeoff/artifacts/C026-jump-point-search-rooms-diagnostics-keep.md` captures the first JPS diagnostics wave and shows that the current bounded stop rule collapses jump length on branch-heavy maps, leaving rooms slow because the heuristic still spreads over a large search surface.
- `loops/pathfinding-algorithm-bakeoff/artifacts/C027-jump-point-search-stop-rule-revert.md` captures the reverted less conservative JPS stop-rule candidate and shows that recovering long jumps is not enough if the rooms path cost regresses from `400` to `472`.
- `loops/pathfinding-algorithm-bakeoff/artifacts/C028-jump-point-search-shortest-path-surface-keep.md` captures the shortest-path-surface diagnostics wave and shows that the frozen optimal surfaces are themselves overwhelmingly branch-dominated under the current 4-way classifier.
- `loops/pathfinding-algorithm-bakeoff/artifacts/C029-post-jps-selection-keep.md` captures the post-JPS selection cycle and emits `specs/benchmark-capture-reliability-v0/` as the next bounded implementation packet.
- `loops/pathfinding-algorithm-bakeoff/artifacts/C030-post-harness-selection-keep.md` captures the next selection step after harness hardening and points the loop back at `specs/rectangular-symmetry-reduction-materialization-v0/`.
- `loops/pathfinding-algorithm-bakeoff/artifacts/C031-rectangular-symmetry-reduction-materialization-keep.md` captures the kept materialized RSR implementation wave and points the loop back to selection now that the residual RSR packet is closed.
- `loops/pathfinding-algorithm-bakeoff/artifacts/C032-weighted-grid-and-dijkstra-keep.md` captures the first weighted-terrain packet and points the loop at weighted fixture and benchmark selection.
- `loops/pathfinding-algorithm-bakeoff/artifacts/C033-topological-fracture-search-intake-keep.md` captures the TFS intake review and records that the algorithm needs polygon-scene corpus, Euclidean oracle, and environment-contract foundations before any implementation packet.
- `loops/pathfinding-algorithm-bakeoff/artifacts/C034-weighted-benchmark-pack-selection-keep.md` captures the weighted follow-up selection cycle and emits `specs/weighted-benchmark-pack-v0/` as the next bounded packet.
- `loops/pathfinding-algorithm-bakeoff/artifacts/C035-weighted-next-algorithm-selection-keep.md` captures the reopened weighted selection cycle and emits `specs/weighted-astar-v0/` as the next bounded packet now that the repo has a canonical weighted `Dijkstra` baseline artifact.
- `loops/pathfinding-algorithm-bakeoff/artifacts/C036-weighted-astar-first-wave-keep.md` captures the first weighted `AStar` benchmark wave, keeps `weighted-astar-v0`, and points the next cycle at weighted evaluator-selection rather than another immediate weighted algorithm packet.
- `loops/pathfinding-algorithm-bakeoff/artifacts/C037-weighted-pack-expansion-keep.md` captures the widened weighted comparison wave, keeps weighted `AStar` as the portfolio leader on `4/6` scenarios, and points the next cycle at explaining the `weighted-warehouse-lanes-24x18` and `weighted-comb-trap-20x10` losses.
- `loops/pathfinding-algorithm-bakeoff/artifacts/C038-weighted-astar-loss-diagnostics-keep.md` captures the weighted diagnostic wave and shows that the widened-pack losses split into a warehouse-like weak-heuristic/stale-pop mode and a comb-like equal-`f` plateau mode.
- `loops/pathfinding-algorithm-bakeoff/artifacts/C039-weighted-astar-cost-first-equal-f-revert.md` captures the reverted global comparator experiment and shows that flipping the weighted loss slices into wins is not enough if the frozen uniform `AStar` baseline collapses.
- `loops/pathfinding-algorithm-bakeoff/artifacts/C040-weighted-only-guidance-selection-keep.md` captures the weighted-only tuning selection cycle and emits `specs/weighted-astar-guidance-v0/` as the next bounded packet.
- `loops/pathfinding-algorithm-bakeoff/artifacts/C041-weighted-astar-guidance-revert.md` captures the reverted weighted-only guidance implementation wave and shows that the first all-weighted-grid gate preserves uniform control but drops the widened weighted standing from `4/6` wins to `3/6`.
- `loops/pathfinding-algorithm-bakeoff/artifacts/C042-plateau-run-guidance-selection-keep.md` captures the reopened weighted selection cycle and emits `specs/weighted-astar-plateau-run-guidance-v0/` as the next bounded packet after narrowing the next branch to comb-like low-churn plateau guidance.
- `loops/pathfinding-algorithm-bakeoff/artifacts/C043-weighted-astar-plateau-run-guidance-revert.md` captures the reverted plateau-run implementation wave and shows that the narrow goal-cost plateau gate preserves uniform control but fails to rescue either target weighted loss slice.
- `loops/pathfinding-algorithm-bakeoff/artifacts/C044-post-c043-selection-keep.md` captures the post-`C043` selection cycle and emits `specs/weighted-astar-slack-churn-diagnostics-v0/` as the next bounded packet for the warehouse-like stale-pop/slack slice.
- `loops/pathfinding-algorithm-bakeoff/artifacts/C045-post-c044-selection-keep.md` captures the post-`C044` selection cycle and emits `specs/weighted-astar-goal-bound-pruning-v0/` as the next bounded packet for the warehouse-like post-goal tail.
- `loops/pathfinding-algorithm-bakeoff/artifacts/C046-weighted-astar-goal-bound-pruning-revert.md` captures the reverted incumbent-bound implementation wave and shows that the packet regressed every weighted benchmark while improving weighted visited nodes by only one node per slice.
- `specs/bidirectional-bfs-v0/` is implemented and validated.
- `specs/jump-point-search-v0/` remains as the broader ancestor spec, but it is now superseded for the current 4-way contract by `specs/jump-point-search-cardinal-pruning-v0/`.
- `specs/jump-point-search-cardinal-pruning-v0/` is implemented and validated.
- `specs/rectangular-symmetry-reduction-v0/` is implemented and validated.
- `specs/path-validation-helpers-v0/` is implemented and validated.
- `specs/weighted-benchmark-pack-v0/` is implemented and validated.
- `specs/weighted-astar-v0/` is implemented and validated.
- `specs/weighted-benchmark-pack-expansion-v0/` is implemented and validated.
- `specs/weighted-astar-guidance-v0/` has been implemented, evaluated, and reverted; its failed-wave evidence is preserved under `loops/pathfinding-algorithm-bakeoff/artifacts/C041-*`.
- `specs/weighted-astar-plateau-run-guidance-v0/` has been implemented, evaluated, and reverted; its failed-wave evidence is preserved under `loops/pathfinding-algorithm-bakeoff/artifacts/C043-*`.
- `specs/weighted-astar-slack-churn-diagnostics-v0/` is implemented and validated through the phase-aware weighted diagnostics in `src/algorithms/astar.rs`, the widened weighted-pack assertions in `tests/weighted_benchmark_scenario_pack_v0.rs`, and the refreshed `C044` scenario diagnostics.
- `specs/weighted-astar-goal-bound-pruning-v0/` has been implemented, evaluated, and reverted; its failed-wave evidence is preserved under `loops/pathfinding-algorithm-bakeoff/artifacts/C046-*`.
- `artifacts/benchmark-reports/dijkstra-weighted-benchmark-pack-v0-alpha.json` is the canonical weighted `Dijkstra` report artifact on the frozen weighted pack.
- `artifacts/benchmark-reports/astar-weighted-benchmark-pack-v0-alpha.json` is the canonical weighted `AStar` report artifact on the same weighted pack and schema.
- `artifacts/benchmark-reports/astar-vs-dijkstra-weighted-benchmark-pack-v0-alpha.md` is the widened weighted comparison summary on the six-scenario weighted pack and should be treated as the current weighted portfolio baseline.
- `artifacts/benchmark-reports/astar-weighted-benchmark-pack-v0-alpha-vs-c039-candidate.md` is the canonical same-algorithm candidate-wave artifact for preserved weighted `AStar` tuning evidence.
- `examples/inspect_weighted_astar.rs` is now the reusable diagnostics entry point for weighted scenario-level A* inspection work.
- `examples/inspect_astar_rooms.rs` is now the reusable diagnostics entry point for scenario-level A* inspection work.
- `examples/inspect_jump_point_search_rooms.rs` is now the reusable diagnostics entry point for scenario-level JPS inspection work.
- `examples/inspect_shortest_path_surface.rs` is now the reusable diagnostics entry point for scenario-level shortest-path-surface topology analysis.
- `loops/pathfinding-algorithm-bakeoff/artifacts/C049-candidate-wave-reporting-selection-keep.md` captures the post-portfolio selection cycle and records why candidate-wave reporting outranked another immediate weighted packet.
- `loops/pathfinding-algorithm-bakeoff/artifacts/C050-post-c049-selection-keep.md` captures the next weighted selection cycle and records why the new candidate-wave evidence still does not justify another bounded weighted packet.
- `loops/pathfinding-algorithm-bakeoff/artifacts/C051-weighted-mechanism-surface-ranking-keep.md` captures the next selection refinement cycle and records the ranked order of future warehouse-focused mechanism surfaces.
- `loops/pathfinding-algorithm-bakeoff/artifacts/C052-post-c051-selection-keep.md` captures the next selection cycle and emits the goal-cost-band diagnostics packet that distinguishes goal-cost plateau work from sub-incumbent post-goal work.
- `loops/pathfinding-algorithm-bakeoff/artifacts/C053-post-goal-ordering-diagnostics-keep.md` captures the kept goal-cost-band diagnostics wave and records why comparator-style weighted follow-ups are now demoted beneath regrowth-focused work.
- `loops/pathfinding-algorithm-bakeoff/artifacts/C054-post-goal-regrowth-diagnostics-keep.md` captures the kept regrowth diagnostics wave and records that warehouse generates substantial new accepted work after first goal discovery while comb and ridge remain near-zero controls.
- `loops/pathfinding-algorithm-bakeoff/artifacts/C055-post-c054-selection-keep.md` captures the next selection cycle and emits the regrowth-composition diagnostics packet that distinguishes first-touch exploration from improvement churn.
- `loops/pathfinding-algorithm-bakeoff/artifacts/C056-post-goal-regrowth-composition-keep.md` captures the kept regrowth-composition diagnostics wave and records that warehouse regrowth is mostly first-touch discovery rather than improvement churn.
- `loops/pathfinding-algorithm-bakeoff/artifacts/C057-post-c056-selection-keep.md` captures the next selection cycle and emits the first-touch-regrowth slack diagnostics packet that distinguishes positive-slack late discovery from low-slack cleanup.
- `loops/pathfinding-algorithm-bakeoff/artifacts/C058-first-touch-regrowth-slack-diagnostics-keep.md` captures the kept slack diagnostics wave and records that warehouse late first-touch discoveries are overwhelmingly positive-slack while comb and ridge remain zero or near-zero controls.
- `loops/pathfinding-algorithm-bakeoff/artifacts/C059-post-c058-selection-keep.md` captures the next selection cycle and records that the current evidence is still not enough to emit another weighted packet honestly.
- `loops/pathfinding-algorithm-bakeoff/artifacts/C060-continuous-foundation-selection-keep.md` captures the next portfolio refill cycle and emits `continuous-polygonal-foundation-v0` as the ready bounded packet for the deferred continuous lane.
- `loops/pathfinding-algorithm-bakeoff/artifacts/C061-continuous-polygonal-foundation-keep.md` captures the kept implementation wave that turns the continuous polygon-scene substrate into a validated public foundation.
- `loops/pathfinding-algorithm-bakeoff/artifacts/C062-polygon-scene-pack-expansion-selection-keep.md` captures the next continuous selection cycle and emits `polygon-scene-pack-expansion-v0` as the next bounded packet before direct TFS work.
- `loops/pathfinding-algorithm-bakeoff/artifacts/C063-polygon-scene-pack-expansion-keep.md` captures the kept implementation wave that widens the deterministic polygon pack from three scenes to six.
- `loops/pathfinding-algorithm-bakeoff/artifacts/C064-topological-fracture-search-selection-keep.md` captures the first bounded TFS selection packet now that the widened six-scene pack exists.
- `loops/pathfinding-algorithm-bakeoff/artifacts/C065-continuous-competitor-portfolio-research-keep.md` captures the Tavily-backed competitor research wave that reranks the first direct exact comparator toward visibility-graph search and keeps TFS emitted but deferred.
- `loops/pathfinding-algorithm-bakeoff/artifacts/C066-visibility-graph-selection-keep.md` captures the next continuous selection cycle and emits `specs/visibility-graph-v0/` as the first canonical exact comparator on the current polygon-scene contract.
- `loops/pathfinding-algorithm-bakeoff/artifacts/C067-visibility-graph-first-wave-keep.md` captures the kept implementation wave that lands the first exact continuous baseline on the current polygon-scene contract.
- `loops/pathfinding-algorithm-bakeoff/artifacts/C068-topological-fracture-search-reactivation-keep.md` captures the next continuous selection cycle and reactivates `specs/topological-fracture-search-v0/` now that the canonical exact comparator exists.
- `loops/pathfinding-algorithm-bakeoff/artifacts/C069-topological-fracture-search-first-wave-keep.md` captures the kept implementation wave that lands the first bounded TFS descendant on the current polygon-scene contract.
- `loops/pathfinding-algorithm-bakeoff/artifacts/C070-continuous-benchmark-selection-keep.md` captures the next continuous selection cycle and emits `specs/continuous-algorithm-comparison-benchmark-v0/` before the lane adds another continuous family.
- `loops/correctness-oracle-matrix/artifacts/C004-uniform-benchmark-correctness-selection-keep.md` captures the uniform benchmark smoke-correctness packet that now gives both frozen benchmark packs manifest-backed oracle coverage.
- `loops/benchmark-harness-foundation/artifacts/C006-benchmark-candidate-wave-reporting-keep.md` captures the kept same-algorithm candidate-wave packet and closes the current harness refill branch.
