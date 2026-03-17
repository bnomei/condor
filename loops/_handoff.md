# Loop handoff

Last updated: 2026-03-17T08:41:49Z

## Current focus
- `grand-plan-integration`: `C022` reranked from the post-
  `tra-star-waypoint-database-fixed-demotion-rule-v0` baseline and closed
  `blocked`; practical-navmesh has advanced by one more concrete descendant,
  but the remaining branch set is still only family-level buckets.
- `partial-path-return-surface-selection`: completed; `C001` blocked and `C002`
  emitted `specs/partial-path-replanning-foundation-v0/`, and that packet is
  now landed.
- `fallback-return-surface-selection`: completed; `C001` emitted
  `specs/fallback-replanning-foundation-v0/`, and that packet is now landed.
- `post-field-d-star-selection`: completed; `C001` blocked, `C002` emitted
  `specs/moving-goal-replanning-foundation-v0/`, and that packet is now
  landed.
- `field-d-star-surface-selection`: `C001` completed with `emit-spec`; emitted
  `specs/interpolated-replanning-foundation-v0/` as the concrete widening
  packet before `field-d-star-v0`, and that packet is now landed.
- `post-cost-aware-selection`: `C004` completed with `emit-spec`; emitted
  `specs/tra-star-waypoint-database-fixed-admission-threshold-v0/` as one
  concrete admission/retention descendant, and that packet is now landed.
- `post-fixed-admission-threshold-selection`: `C001` completed with
  `emit-spec`; emitted
  `specs/tra-star-waypoint-database-fixed-promotion-rule-v0/` as one
  concrete post-threshold promotion descendant, and that packet is now
  landed.
- `post-fixed-promotion-selection`: `C001` completed with `emit-spec`;
  emitted `specs/tra-star-waypoint-database-fixed-demotion-rule-v0/` as one
  concrete post-promotion demotion descendant, and that packet is now
  landed.
- `ecosystem-productization-selection`: `C001` completed with `emit-spec`;
  emitted `specs/solver-portfolio-catalog-v0/` as the bounded reusable
  catalog surface on the landed productization lane, and that packet is now
  landed.
- `ecosystem-productization-selection`: `C002` completed with `emit-spec`;
  emitted `specs/solver-portfolio-catalog-export-v0/` as the bounded
  canonical export surface on the landed productization lane, and that packet
  is now landed.
- `replanning-productization-selection`: `C001` completed with `emit-spec`;
  emitted `specs/interpolated-replanning-capture-catalog-v0/` as the bounded
  stable capture/report catalog on the landed replanning lane, and that packet
  is now landed.
- `ecosystem-productization-selection`: `C003` completed with `emit-spec`;
  emitted `specs/consumer-surface-index-v0/` as the bounded stable discovery
  index over the landed productization packet set, and that packet is now
  landed.
- `ecosystem-productization-selection`: `C004` completed with `blocked`;
  rechecked the post-`consumer-surface-index-v0` baseline and confirmed that
  the remaining ecosystem/productization follow-ons are still family-level
  rather than one concrete user-facing packet.
- `grand-plan-integration`: `C032` reranked from the post-
  `consumer-surface-index-v0` baseline and closed `blocked`; no further
  implementation-ready packet is emitted because the surviving
  ecosystem/productization, practical-navmesh, and replanning branches remain
  family-level.
- `post-tra-star-selection`: `C001` completed with `emit-spec`; emitted `specs/tra-star-portal-transition-cache-v0/` as one concrete post-`tra-star-v0` practical-navmesh descendant.
- `pathfinding-algorithm-bakeoff`: `C080` completed with `blocked` after reranking from the live post-adapter baseline; the old `C079` mesh-adapter checkpoint and its emitted follow-on wave are already landed, so there is no honest fresh bounded packet to emit until one concrete descendant becomes repo-grounded beyond the remaining family-level buckets
- `map-corpus-excavation`: `C008` completed with `keep`; the live six-scenario weighted evaluator is still sufficient because no weighted failure family escapes the current ridge/warehouse/heuristic-traps trio, so no new corpus packet is emitted
- `benchmark-harness-foundation`: `C010` completed with `keep`; no new reporting or capture bottleneck is documented beyond the already-landed pairwise, portfolio, and candidate-wave surfaces, so no new harness packet is emitted
- `correctness-oracle-matrix`: `C009` completed with `keep`; the newer interpolated replanning and pragmatic or exact navmesh descendants still fit the already-documented multi-model oracle policy, so no new correctness packet is emitted
- repo-wide mayor rerank after the ordered corpus/harness probes still leaves
  the corpus, correctness, and harness lanes parked, but replanning now has
  one ready emitted spec rather than another ready loop
- `correctness-oracle-matrix`: `C004` closes `uniform-benchmark-correctness-fixture-pack-v0`, so both frozen benchmark packs now have manifest-backed smoke correctness while the toy fixtures keep the no-path surfaces
- `benchmark-harness-foundation`: `C006` closes the same-algorithm candidate-wave packet, so the harness now has pairwise, portfolio, and incumbent-versus-candidate reporting surfaces on the current report schema
- `map-corpus-excavation`: `C003` is still the latest closed corpus cycle, and its emitted packet `weighted-benchmark-pack-expansion-v0` is now implemented; the corpus lane should reopen only if the weighted evaluator needs further breadth
- Execution mode: adaptive

## Reservations
- (none)

## Active loops
- `map-corpus-excavation`: parked; `C001` through `C008` are closed, `weighted-benchmark-pack-expansion-v0` is implemented, and the lane should reopen only if the weighted evaluator still lacks breadth after the widened six-scenario pack or one narrower lineage/provenance discriminator becomes the minimum remaining gap
- `correctness-oracle-matrix`: parked; `C001` through `C009` are closed, both frozen benchmark packs now have manifest-backed smoke correctness and the newer interpolated and navmesh descendants still fit the current oracle policy, and the lane should reopen only if a new problem model, fixture schema, or repeated executable witness-helper gap becomes real
- `pathfinding-algorithm-bakeoff`: parked; `C057` through `C080` are closed, the adapter checkpoint and emitted post-adapter wave are already landed on the live repo state, and the loop should reopen only when one concrete next bounded packet becomes repo-grounded beyond the remaining family-level branches
- `benchmark-harness-foundation`: parked; `C001` through `C010` are closed, pairwise/portfolio/candidate-wave reporting are canonical, and the lane should reopen only if another reporting bottleneck becomes real beyond those surfaces
- `grand-plan-integration`: parked; `C001` through `C032` are closed, and the
  loop should reopen only when one practical-navmesh, replanning, or broader
  ecosystem/productization branch narrows below family level strongly enough
  to emit honestly
- `replanning-productization-selection`: completed; `C001` is closed,
  `C001` emitted `specs/interpolated-replanning-capture-catalog-v0/`, and no
  further cycle is needed here unless the post-catalog replanning branch later
  narrows to one concrete follow-on
- `ecosystem-productization-selection`: completed; `C001`, `C002`, `C003`,
  and `C004` are closed, `C001` emitted
  `specs/solver-portfolio-catalog-v0/`, `C002` emitted
  `specs/solver-portfolio-catalog-export-v0/`, `C003` emitted
  `specs/consumer-surface-index-v0/`, `C004` stayed `blocked`, and no further
  cycle is needed here unless the post-index ecosystem/productization branch
  later narrows to one concrete follow-on
- `post-cost-aware-selection`: completed; `C001` through `C004` are closed,
  `C004` emitted `specs/tra-star-waypoint-database-fixed-admission-threshold-v0/`,
  and no further cycle is needed here unless the practical-navmesh lane later
  needs a new narrower selection loop
- `post-fixed-admission-threshold-selection`: completed; `C001` is closed,
  `C001` emitted `specs/tra-star-waypoint-database-fixed-promotion-rule-v0/`,
  and no further cycle is needed here unless the practical-navmesh lane later
  needs a new narrower selection loop
- `post-fixed-promotion-selection`: completed; `C001` is closed, `C001`
  emitted `specs/tra-star-waypoint-database-fixed-demotion-rule-v0/`, and no
  further cycle is needed here unless the practical-navmesh lane later needs
  a new narrower selection loop
- `partial-path-return-surface-selection`: completed; `C001` and `C002` are
  closed and no further cycle is needed because the emitted foundation packet
  has landed
- `fallback-return-surface-selection`: completed; `C001` is closed and no
  further cycle is needed because the emitted foundation packet has landed
- `post-field-d-star-selection`: completed; `C001` blocked and `C002` emitted
  `specs/moving-goal-replanning-foundation-v0/`, so no further cycle is
  needed here because the emitted foundation packet has landed and the branch
  now returns to `grand-plan-integration`

## Blockers
- (none)

## Next ready loops
- (none)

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

## 2026-03-15 — practical-navmesh descendant selection

- Selection closed: the broad `channel-search-family-v0` branch narrows to one bounded descendant, `channel-search-v0`.
- Keep deferred: `TA*`, `TRA*`, repeated-refinement variants, and preprocessing-heavy acceleration.
- Implementation now proceeds via `specs/channel-search-v0/` rather than reopening the family packet.

## 2026-03-15 — channel-search-v0 landed

- The bounded pragmatic navmesh descendant `channel-search-v0` is now implemented.
- Follow-on recommendation: run a short selection loop that emits `ta-star-v0` as the next bounded descendant.
- Keep deferred: `TRA*`, preprocessing-heavy acceleration, and any rebundled `channel-search-family-v0` packet.

## 2026-03-15 — ta-star-selection C001 reserved

- Active loop: `loops/ta-star-selection/`
- Cycle: `C001`
- Owner: `worker:019cf1ed-3da0-7083-be8e-78c7f5d7c5ce`
- Lock: `spec:ta-star-v0`
- Objective: emit a bounded `ta-star-v0` packet if repository evidence supports `TA*` as the next repeated-refinement pragmatic navmesh descendant after `channel-search-v0`.

## 2026-03-15 — ta-star-selection complete

- `loops/ta-star-selection/` cycle `C001` completed with `emit-spec`.
- Emitted packet: `specs/ta-star-v0/`.
- Next active work: `specs/ta-star-v0/tasks.md` `T001` reserved for `worker:019cf1f3-b3df-78a0-8ca5-56a87efb7ab4`.

## 2026-03-15 — ta-star-v0 landed

- `ta-star-v0` is now implemented and closed.
- There is no next ready practical-navmesh spec yet.
- The next honest move is another short narrowing loop for the third pragmatic navmesh descendant after `ta-star-v0`.

## 2026-03-15 — post-ta-star scout result

- Read-only scouting after `ta-star-v0` indicates the next honest packet is likely a prepared-navmesh substrate packet, not direct `TRA*` implementation.
- Reason: pragmatic navmesh preprocessing is still missing a builder/prepared control surface analogous to the repo's existing preprocessing patterns.
- Next autonomous step should be a short narrowing loop that emits that substrate spec.

## 2026-03-15 — prepared-navmesh-selection C001 reserved

- Active loop: `loops/prepared-navmesh-selection/`
- Cycle: `C001`
- Owner: `worker:019cf209-bd0c-7ac1-98ba-5728308d07b7`
- Lock: `spec:prepared-navmesh-foundation-v0`
- Objective: determine whether `prepared-navmesh-foundation-v0` is the next bounded prerequisite before any direct `TRA*` packet.

## 2026-03-15 — prepared-navmesh-selection complete

- `loops/prepared-navmesh-selection/` cycle `C001` completed with `emit-spec`.
- Emitted packet: `specs/prepared-navmesh-foundation-v0/`.
- Recommended next reservation: `T001` in `specs/prepared-navmesh-foundation-v0/tasks.md`.

## 2026-03-15 — prepared-navmesh-foundation-v0 active

- Active spec work: `prepared-navmesh-foundation-v0` `T001`
- Owner: `worker:019cf216-772e-7e22-85f3-75c963cd78c2`
- Follow-on remains unchanged until the substrate lands: keep direct `TRA*` deferred.

## 2026-03-15 — prepared-navmesh-foundation-v0 landed

- `prepared-navmesh-foundation-v0` is now implemented and closed.
- The repo now has a reusable prepared-navmesh builder/artifact substrate for later descendants.

## 2026-03-16 — grand-plan-integration C014 blocked

- `loops/grand-plan-integration/` cycle `C014` completed with `blocked`; no
  spec emitted.
- Post-moving-goal-`FieldDStar` rerank result: the replanning branch remains
  the most plausible next lane, but the remaining partial-path or fallback
  work still needs a broader return-surface decision before one bounded
  descendant can be emitted honestly.
- The parked practical-navmesh branch still remains narrowed only to broader
  scored/cost-aware versus broader multi-tier family buckets.
- Next honest move: keep both branches parked until one concrete bounded
  descendant is repo-grounded strongly enough to emit without inventing a
  packet.
- The next honest step is a new descendant-selection pass on top of this substrate, not a rebundled family packet.

## 2026-03-15 — tra-star-selection C001 reserved

- Active loop: `loops/tra-star-selection/`
- Cycle: `C001`
- Owner: `worker:019cf21f-4c88-7422-a2d8-e8e6c5e17ef4`
- Lock: `spec:tra-star-v0`
- Objective: determine whether `tra-star-v0` is now the next bounded descendant on top of the prepared-navmesh substrate.

## 2026-03-15 — tra-star-selection complete

- `loops/tra-star-selection/` cycle `C001` completed with `emit-spec`.
- Emitted packet: `specs/tra-star-v0/`.
- Next active work: `specs/tra-star-v0/tasks.md` `T001` reserved for `worker:019cf226-3d36-7113-a661-71a136792b8d`.

## 2026-03-15 — tra-star-v0 landed

- `tra-star-v0` is now implemented and closed.
- The first bounded preprocessing-aware pragmatic-navmesh descendant is in place on top of the prepared substrate.
- Any next move should start from the now-landed descendant set rather than reopening the deferred family packet.

## 2026-03-15 — grand-plan-integration C004 complete

- `loops/grand-plan-integration/` cycle `C004` completed with `emit-spec`.
- Emitted packet: `specs/anya-v0/`.
- Next active work: reserve `T001` in `specs/anya-v0/tasks.md`.

## 2026-03-15 — anya-v0 T001 reserved

- Active spec work: `anya-v0` `T001`.
- Owner: `worker:019cf268-deca-7f73-b490-847ffc57385f`.
- Follow-on remains unchanged until the packet lands: keep `field-d-star-v0` and broader pragmatic-navmesh family rebundling deferred.

## 2026-03-15 — anya-v0 landed

- `anya-v0` is now implemented and closed.
- The any-angle lane now has landed bounded descendants for `theta-star`, `lazy-theta-star`, and `anya` on the shared public contract.
- The next honest move is to reopen `grand-plan-integration` for a fresh rerank, not to guess between `field-d-star-v0` and the next pragmatic-navmesh follow-on.

## 2026-03-15 — grand-plan-integration C005 blocked

- `loops/grand-plan-integration/` cycle `C005` completed with `blocked`.
- Exact blocker: `field-d-star-v0` still needs float/interpolated replanning surface widening, while practical navmesh still needs a short narrowing loop to pick one concrete post-`tra-star-v0` descendant.
- Next active loop: `loops/post-tra-star-selection/` `C001`.

## 2026-03-15 — post-tra-star-selection ready

- Active loop: `loops/post-tra-star-selection/`.
- Status: ready.
- Objective: determine whether one concrete post-`tra-star-v0` practical-navmesh descendant can now be emitted honestly.

## 2026-03-15 — post-tra-star-selection complete

- `loops/post-tra-star-selection/` cycle `C001` completed with `emit-spec`.
- Emitted packet: `specs/tra-star-portal-transition-cache-v0/`.
- Ranked above nearest practical-navmesh alternatives because it reuses the
  landed prepared substrate and current navmesh benchmark/report surfaces
  without requiring another substrate or policy-family narrowing loop.
- Keep deferred: waypoint-database descendants, broader cross-query cache
  bundles, mesh-repartitioning substrate work, and rebundled
  `Channel Search` / `TA*` / `TRA*` rollout.

## 2026-03-15 — tra-star-portal-transition-cache-v0 packet closed

- Packet `specs/tra-star-portal-transition-cache-v0/` is now implemented and
  closed through `T001`-`T003`.
- Bounded navmesh capture/benchmark support for
  `tra-star-portal-transition-cache` landed on existing preprocess/query
  surfaces, and the canonical artifact is:
  `artifacts/benchmark-reports/tra-star-portal-transition-cache-navmesh-benchmark-pack-v0-alpha.json`.
- Defer stance unchanged: keep `field-d-star-v0` deferred until
  float/interpolated widening is justified, and keep broader practical-navmesh
  family rebundling deferred.

## 2026-03-15 -- waypoint-database-selection ready

- Active loop: `loops/waypoint-database-selection/`.
- Status: ready.
- Objective: choose one concrete waypoint-database construction/invalidation policy for the next reuse-first post-cache practical-navmesh descendant.

## 2026-03-15 -- waypoint-database-selection complete

- `loops/waypoint-database-selection/` cycle `C001` completed with `emit-spec`.
- Emitted packet: `specs/tra-star-waypoint-database-static-v0/`.
- Chosen policy: deterministic static waypoint database built from prepared portal connectivity at prepare-time, with rebuild-only invalidation when the prepared artifact is rebuilt.
- Why this outranked nearest waypoint alternatives:
  - reuse-first fit on landed prepared substrate and current navmesh preprocess/query benchmark-report surfaces
  - one bounded policy packet now, no unresolved lazy/adaptive waypoint tuning branch inside the emitted scope
  - no reopening of cross-query family bundles or mesh-repartitioning work
- Recommended next action: reserve `specs/tra-star-waypoint-database-static-v0/tasks.md` `T001`.

## 2026-03-15 — tra-star-waypoint-database-static-v0 landed

- `waypoint-database-selection/C001` emitted `tra-star-waypoint-database-static-v0`, and that packet is now implemented and closed.
- The practical-navmesh lane now has another bounded reuse-first descendant above the prepared substrate.
- Next honest move is a fresh rerank, not another guessed family follow-on.

## 2026-03-15 — grand-plan-integration C006 blocked

- `loops/grand-plan-integration/` cycle `C006` completed with `blocked`.
- No spec emitted.
- Comparison outcome: a direct bounded `FieldDStar`-branch widening packet is still under-narrowed, and the post-waypoint practical-navmesh branch still has no selected concrete next descendant.
- Single unresolved control-plane gap: one concrete post-waypoint practical-navmesh descendant is not yet selected.
- Leading next move: run `loops/post-waypoint-selection/` `C001`.
- Defer stance unchanged: keep `field-d-star-v0` deferred until a bounded float/interpolated widening packet is itself narrowed.

## 2026-03-15 — post-waypoint-selection C001 emit-spec

- Active loop closed: `loops/post-waypoint-selection/` `C001` completed with
  `emit-spec`.
- Emitted packet: `specs/tra-star-waypoint-database-lazy-query-v0/`.
- Why selected: smallest reuse-first post-waypoint practical-navmesh
  descendant that stays bounded on landed prepared substrate and current
  benchmark/report surfaces.
- Defer stance: keep adaptive/multi-tier waypoint policy families, hybrid
  waypoint bundles, mesh-repartitioning, and `field-d-star-v0` deferred.

## 2026-03-15 — tra-star-waypoint-database-lazy-query-v0 landed

- `specs/tra-star-waypoint-database-lazy-query-v0/` is now implemented and closed.
- This resolves the emitted packet from `loops/post-waypoint-selection/` `C001`.
- Next honest move: run `loops/grand-plan-integration/` for a fresh rerank after the post-waypoint lazy-query landing.
- Keep deferred: `field-d-star-v0` widening, adaptive/multi-tier waypoint policy families, hybrid bundles, and mesh-repartitioning.

## 2026-03-15 — grand-plan-integration C007 blocked

- `loops/grand-plan-integration/` cycle `C007` completed with `blocked`; no spec emitted.
- Post-lazy-query rerank result: `field-d-star-v0` remains deferred on bounded widening, and practical-navmesh still needs one concrete post-lazy-query descendant selection.
- Single unresolved gap: one concrete reuse-first post-lazy-query practical-navmesh descendant is not selected.
- Next honest move: run `loops/post-lazy-waypoint-selection/` `C001`.

## 2026-03-15 — post-lazy-waypoint-selection C001 emit-spec

- Active loop closed: `loops/post-lazy-waypoint-selection/` `C001` completed
  with `emit-spec`.
- Emitted packet: `specs/tra-star-waypoint-database-adaptive-lru-v0/`.
- Why selected: smallest bounded post-lazy-query reuse-first practical-navmesh
  descendant without reopening disallowed family bundles.
- Defer stance: keep multi-tier/scored waypoint policy families, hybrid
  bundles, mesh-repartitioning, and `field-d-star-v0` deferred.

## 2026-03-15 — tra-star-waypoint-database-adaptive-lru-v0 landed

- `specs/tra-star-waypoint-database-adaptive-lru-v0/` is now implemented and closed.
- This resolves the emitted packet from `loops/post-lazy-waypoint-selection/` `C001`.
- Next honest move: run `loops/grand-plan-integration/` for a fresh rerank after adaptive-LRU landing.
- Keep deferred: `field-d-star-v0` widening, multi-tier/scored waypoint policy families, hybrid bundles, and mesh-repartitioning.

## 2026-03-15 — grand-plan-integration C008 blocked

- `loops/grand-plan-integration/` cycle `C008` completed with `blocked`; no spec emitted.
- Post-adaptive-LRU rerank result: `field-d-star-v0` remains deferred on bounded float/interpolated widening, and practical-navmesh still needs one concrete post-adaptive-LRU descendant selection.
- Single unresolved control-plane gap: one concrete reuse-first post-adaptive-LRU practical-navmesh descendant is not selected.
- Next honest move: run one short post-adaptive-LRU practical-navmesh narrowing cycle and select exactly one concrete descendant.

## 2026-03-15 — post-adaptive-lru-selection C001 emit-spec

- `loops/post-adaptive-lru-selection/` cycle `C001` completed with `emit-spec`.
- Emitted packet: `specs/tra-star-waypoint-database-two-tier-lru-v0/`.
- Why selected: smallest bounded post-adaptive-LRU reuse-first practical-navmesh descendant that stays on landed prepared substrate and current benchmark/report surfaces.
- Defer stance: keep scored/cost-aware waypoint-policy families, broader multi-tier variants beyond this one fixed shape, hybrid bundles, mesh-repartitioning, and `field-d-star-v0` deferred.

## 2026-03-15 — tra-star-waypoint-database-two-tier-lru-v0 landed

- Packet `specs/tra-star-waypoint-database-two-tier-lru-v0/` is now implemented and closed.
- Landed surfaces: `src/algorithms/tra_star.rs`, `src/lib.rs`, `tests/tra_star_waypoint_database_two_tier_lru_v0.rs`, `examples/capture_benchmark_report.rs`, `benches/baseline.rs`.
- Validation closed with `cargo test --test tra_star_waypoint_database_two_tier_lru_v0`, `cargo bench --bench baseline -- tra-star`, `cargo fmt --all`, and `cargo clippy --all-targets --all-features -- -D warnings`.
- Next honest loop move: rerun `loops/grand-plan-integration/` for one fresh cross-lane rerank from the post-two-tier-LRU baseline.

## 2026-03-15 — grand-plan-integration C009 blocked

- `loops/grand-plan-integration/` cycle `C009` completed with `blocked`; no spec emitted.
- Post-two-tier-LRU rerank result: `field-d-star-v0` remains deferred on bounded float/interpolated widening, and practical-navmesh still needs one concrete post-two-tier-LRU descendant selection.
- Single unresolved control-plane gap: one concrete reuse-first post-two-tier-LRU practical-navmesh descendant is not selected.
- Next honest move: run one short post-two-tier-LRU practical-navmesh narrowing cycle and select exactly one concrete descendant.

## 2026-03-15 — post-two-tier-lru-selection C001 emit-spec

- `loops/post-two-tier-lru-selection/` cycle `C001` completed with `emit-spec`.
- Emitted packet: `specs/tra-star-waypoint-database-cost-aware-eviction-v0/`.
- Why selected: smallest bounded post-two-tier-LRU reuse-first practical-navmesh descendant that stays on landed prepared substrate and current benchmark/report surfaces.
- Defer stance: keep broader scored/cost-aware policy families, broader multi-tier families, hybrid bundles, mesh-repartitioning, and `field-d-star-v0` deferred.

## 2026-03-15 — tra-star-waypoint-database-cost-aware-eviction-v0 landed

- Packet `specs/tra-star-waypoint-database-cost-aware-eviction-v0/` is now implemented and closed.
- Landed surfaces: `src/algorithms/tra_star.rs`, `src/lib.rs`, `tests/tra_star_waypoint_database_cost_aware_eviction_v0.rs`, `examples/capture_benchmark_report.rs`, `benches/baseline.rs`.
- Validation closed with `cargo test --test tra_star_waypoint_database_cost_aware_eviction_v0`, `cargo bench --bench baseline -- tra-star`, `cargo fmt --all`, and `cargo clippy --all-targets --all-features -- -D warnings`.
- Next honest loop move: rerun `loops/grand-plan-integration/` for one fresh cross-lane rerank from the post-cost-aware baseline.

## 2026-03-15 — grand-plan-integration C010 blocked

- `loops/grand-plan-integration/` cycle `C010` completed with `blocked`; no spec emitted.
- Post-cost-aware rerank result: `field-d-star-v0` remains deferred on bounded float/interpolated widening, and practical-navmesh remains narrowed only to family-level post-cost-aware follow-ons.
- Single unresolved control-plane gap: one concrete reuse-first post-cost-aware practical-navmesh descendant is not selected.
- Next honest move: run one short post-cost-aware practical-navmesh narrowing cycle and keep blocked if the repo still cannot narrow beyond family-level buckets.

## 2026-03-15 — post-cost-aware-selection C001 blocked

- Active loop closed: `loops/post-cost-aware-selection/` `C001` completed with `blocked`.
- No descendant emitted: the remaining repo-grounded post-cost-aware options are still broader scored/cost-aware versus broader multi-tier waypoint-policy families.
- Current honest state: no implementation-ready practical-navmesh spec exists from this baseline.

## 2026-03-15 — field-d-star-surface-selection C001 emit-spec

- Active loop closed: `loops/field-d-star-surface-selection/` `C001` completed
  with `emit-spec`.
- Emitted packet: `specs/interpolated-replanning-foundation-v0/`.
- Why selected: smallest honest pre-`FieldDStar` widening packet that reuses
  the landed replanning lane plus the repo's existing float-cost lane
  precedent, without bundling direct algorithm work.
- Defer stance: keep direct `field-d-star-v0`, moving-goal variants,
  partial-path variants, and broad replanning rebundling deferred until this
  foundation lands.
- 2026-03-16: `loops/replanning-result-surface-selection/` `C001` emitted
  `interpolated-replanning-shared-result-surface-v0` as the next concrete
  replanning rebundling descendant. Scope is limited to a shared helper /
  result surface for already-landed interpolated `Found`, `PartialPath`, and
  `Fallback` outcomes across fixed-goal and moving-goal lanes without changing
  search semantics.

- 2026-03-16: `loops/grand-plan-integration/` `C023` reranked after
  `interpolated-replanning-shared-result-surface-v0` landed and closed
  `blocked`; no implementation-ready next packet is emitted because
  practical-navmesh still remains narrowed only to broader post-demotion family
  buckets while replanning still remains narrowed only to broader post-helper
  rebundling families.
- 2026-03-16: `tra-star-waypoint-database-policy-profile-v1` is now
  implemented and validated as the stable `V1` waypoint-cache policy-profile
  surface on the landed fixed admission/promotion/demotion prepared `TRA*`
  stack.
- 2026-03-16: `loops/grand-plan-integration/` `C024` reranked after
  `tra-star-waypoint-database-policy-profile-v1` landed and closed `blocked`;
  no implementation-ready next packet is emitted because practical-navmesh
  still remains narrowed only to broader post-policy-profile family buckets
  while replanning still remains narrowed only to broader post-helper
  rebundling families.
- 2026-03-16: `solver-portfolio-api-v0` is now implemented and validated as
  the thin user-facing recommendation facade over the repo’s current
  best-current picks.
- 2026-03-16: `loops/grand-plan-integration/` `C025` reranked after
  `solver-portfolio-api-v0` landed and closed `blocked`; no implementation-
  ready next packet is emitted because the remaining productization,
  practical-navmesh, and replanning branches still remain family-level.
- 2026-03-16: `loops/grand-plan-integration/` `C026` reranked from the latest
  baseline and emitted `solver-portfolio-integration-guide-v0` as the next
  bounded packet because the repo now has a recommendation facade plus an
  explicitly split public API shape, making an integration guide more honest
  than another family-level algorithm guess.
- 2026-03-16: `solver-portfolio-integration-guide-v0` is now implemented and
  validated as the canonical guide for applying `SolverPortfolio`
  recommendations to Condor's split public APIs.
- 2026-03-16: `loops/grand-plan-integration/` `C027` reranked after
  `solver-portfolio-integration-guide-v0` landed and closed `blocked`; no
  implementation-ready next packet is emitted because practical-navmesh,
  replanning, and broader productization follow-ons still remain family-level.
- 2026-03-16: `loops/grand-plan-integration/` `C028` reranked from the latest
  post-integration-guide baseline and closed `blocked`; broad re-evaluation
  still leaves only family-level practical-navmesh, replanning, and broader
  ecosystem/productization follow-ons rather than one concrete bounded packet.
