# Loop handoff

Last updated: 2026-03-11T20:10:33Z

## Current focus
- `pathfinding-algorithm-bakeoff`: `C033` kept Topological Fracture Search as a deferred continuous-polygonal branch after reviewing `docs/exp-algo.md`; the next clean move is still weighted fixture and benchmark selection rather than direct TFS implementation
- `benchmark-harness-foundation`: the harness now supports canonical report capture and pairwise comparisons across BFS, A*, bidirectional-BFS, JumpPointSearch, and rectangular-symmetry-reduction on the frozen `v0` pack
- `correctness-oracle-matrix`: `C002` kept shared path-validation helpers and closed `path-validation-helpers-v0`; the next clean move is manifest-aware correctness expansion or a later weighted-fixture packet
- `map-corpus-excavation`: the next bounded follow-up is choosing whether to emit a broader fixture-manifest packet beyond the scenario pack
- Execution mode: adaptive

## Reservations
- (none)

## Active loops
- `map-corpus-excavation`: ready; C001 closed with `docs/map-corpus-v0.md`
- `correctness-oracle-matrix`: ready; `C001` and `C002` are closed, and shared correctness helpers now exist under `tests/support/`
- `benchmark-harness-foundation`: ready; the benchmark lane now supports canonical multi-algorithm capture and pairwise comparison artifacts on the frozen `v0` pack
- `pathfinding-algorithm-bakeoff`: ready; `C008` through `C033` are closed, `JumpPointSearch`, the materialized RSR specialist baseline, and the weighted `Dijkstra` foothold are implemented, while TFS is now tracked as a deferred continuous-polygonal branch behind a future foundation packet

## Blockers
- (none)

## Next ready loops
- `map-corpus-excavation`
- `correctness-oracle-matrix`
- `benchmark-harness-foundation`
- `pathfinding-algorithm-bakeoff`

## Notes
- `docs/pathfinding-benchmark-engine-overview.md` remains the ideation note.
- `docs/pathfinding-program.md` is the live program-level coordination document.
- `docs/exp-algo.md` is the current research intake for Topological Fracture Search and should be treated as a deferred continuous-polygonal branch, not as a ready grid-algorithm packet.
- `docs/map-corpus-v0.md` is the first concrete loop artifact and should be treated as the current corpus baseline.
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
- `specs/bidirectional-bfs-v0/` is implemented and validated.
- `specs/jump-point-search-v0/` remains as the broader ancestor spec, but it is now superseded for the current 4-way contract by `specs/jump-point-search-cardinal-pruning-v0/`.
- `specs/jump-point-search-cardinal-pruning-v0/` is implemented and validated.
- `specs/rectangular-symmetry-reduction-v0/` is implemented and validated.
- `specs/path-validation-helpers-v0/` is implemented and validated.
- `examples/inspect_astar_rooms.rs` is now the reusable diagnostics entry point for scenario-level A* inspection work.
- `examples/inspect_jump_point_search_rooms.rs` is now the reusable diagnostics entry point for scenario-level JPS inspection work.
- `examples/inspect_shortest_path_surface.rs` is now the reusable diagnostics entry point for scenario-level shortest-path-surface topology analysis.
