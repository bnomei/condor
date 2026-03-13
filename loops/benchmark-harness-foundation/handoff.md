# Loop Cycle Packet

Loop: `benchmark-harness-foundation`
Cycle: `C010`
Owner: `codex`
Loop state: `ready`
Auto-commit: disabled by default

## Objective
Advance exactly one bounded loop cycle without editing the repo control plane directly.

## Codex CLI Output Contract
- JSON Schema: `scripts/loop_completion_report.schema.json`
- Completion report path: `loops/benchmark-harness-foundation/artifacts/C010-completion-report.json`
- The wrapper stages raw Codex output in a temporary file and only promotes it to `loops/benchmark-harness-foundation/artifacts/C010-completion-report.json` after the JSON parses successfully
- Return one JSON object that satisfies the schema exactly.
- The wrapper will ingest that JSON into `results.jsonl` and state updates. Do not append to loop control-plane files yourself.

## Required Read Order
1. `loops/_handoff.md`
2. `loops/benchmark-harness-foundation/state.json`
3. `loops/benchmark-harness-foundation/ledger.md`
4. recent `loops/benchmark-harness-foundation/results.jsonl`
5. `loops/benchmark-harness-foundation/charter.md`
6. `loops/benchmark-harness-foundation/runner.json`

## Evaluator Contract
- Run `scripts/loop_eval.sh --loop benchmark-harness-foundation`
- Loop-local evaluator config source: `loops/benchmark-harness-foundation/runner.json`
- Shared wrapper defaults are used automatically if a loop-local `runner.json` is absent.

## Loop-Local Runner Config
```json
{
  "owner": "codex",
  "auto_commit": false,
  "packet": {
    "results_tail": 5
  },
  "evaluator": {
    "fast_gates": [
      "cargo check --benches --examples",
      "cargo test --test benchmark_capture_reliability_v0 -- --nocapture"
    ],
    "measure": {
      "command": "cargo bench --bench baseline 'bfs/corpus/synthetic-chokepoint/corpus-gap-wall-128'",
      "profile": "benchmark-harness-criterion-smoke",
      "metadata": {
        "benchmark_id": "bfs/corpus/synthetic-chokepoint/corpus-gap-wall-128",
        "loop_focus": "benchmark-harness"
      }
    }
  }
}
```

## Global Handoff
```md
# Loop handoff

Last updated: 2026-03-13T10:09:00Z

## Current focus
- `pathfinding-algorithm-bakeoff`: `C071` closes `continuous-algorithm-comparison-benchmark-v0`, `C072` emits `continuous-shortest-path-map-v0`, `C073` keeps that packet after opening the repeated-query exact lane on the raw polygon-scene contract, `C074` emits `navmesh-foundation-v0`, `C075` keeps that packet after landing the deterministic manual navmesh substrate, `C076` emits `navmesh-exact-search-contract-v0`, `C077` emits `polyanya-v0`, `C078` keeps that first exact navmesh algorithm wave, and `C079` emits `navmesh-exact-mesh-adapter-v0`; the bakeoff loop is now paused at that checkpoint by user request
- `correctness-oracle-matrix`: `C004` closes `uniform-benchmark-correctness-fixture-pack-v0`, so both frozen benchmark packs now have manifest-backed smoke correctness while the toy fixtures keep the no-path surfaces
- `benchmark-harness-foundation`: `C006` closes the same-algorithm candidate-wave packet, so the harness now has pairwise, portfolio, and incumbent-versus-candidate reporting surfaces on the current report schema
- `map-corpus-excavation`: `C003` is still the latest closed corpus cycle, and its emitted packet `weighted-benchmark-pack-expansion-v0` is now implemented; the corpus lane should reopen only if the weighted evaluator needs further breadth
- Execution mode: adaptive

## Reservations
- (none)

## Active loops
- `map-corpus-excavation`: ready; `C001` through `C003` are closed, `weighted-benchmark-pack-expansion-v0` is implemented, and the next cycle should reopen only if the weighted evaluator still lacks breadth after the widened six-scenario pack
- `correctness-oracle-matrix`: ready; `C001` through `C004` are closed, both frozen benchmark packs now have manifest-backed smoke correctness, and the next cycle is optional until a new problem model, fixture schema, or deeper oracle surface becomes real
- `pathfinding-algorithm-bakeoff`: paused; `C057` through `C079` are closed, the weighted grid lane is parked honestly in selection mode, the continuous polygon-scene foundation and six-scene evaluator are implemented, the first exact continuous pair is benchmarked canonically, the repeated-query exact lane is open, the deterministic manual navmesh substrate is implemented, the reusable exact navmesh evaluator is implemented, the first exact navmesh algorithm wave is kept, and the next ready bounded packet is `navmesh-exact-mesh-adapter-v0` when the loop resumes
- `benchmark-harness-foundation`: ready; `C001` through `C006` are closed, pairwise/portfolio/candidate-wave reporting are canonical, and the next cycle is optional until another reporting bottleneck is real

## Blockers
- (none)

## Next ready loops
- `map-corpus-excavation`
- `correctness-oracle-matrix`
- `benchmark-harness-foundation`

## Notes
- `docs/pathfinding-benchmark-engine-overview.md` remains the ideation note.
- `docs/pathfinding-program.md` is the live program-level coordination document.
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
```

## Charter
```md
# Charter -- benchmark-harness-foundation

Meta:
- Loop: benchmark-harness-foundation -- benchmark harness foundation
- Kind: explore
- Status: ready
- Depends on: `map-corpus-excavation`, `correctness-oracle-matrix`
- Mutable surfaces:
  - `Cargo.toml`
  - `benches/`
  - `docs/`
  - `loops/benchmark-harness-foundation/`
  - `scripts/`
- Fixed surfaces:
  - `src/` algorithm semantics
- Resource locks:
  - none

## Objective
- Define a stable benchmark evaluator, metric set, and baseline-capture procedure so algorithm comparisons later move into prove waves instead of ad hoc timing.

## Success metric
- Primary metric: a frozen `v0` benchmark scenario pack and baseline procedure
- Secondary metrics:
  - rerun clarity
  - scenario stability
  - metric usefulness

## Baseline
- Source: the repo currently has one Criterion bench and no portfolio-wide benchmark policy
- Value: evaluator not yet frozen
- Comparison rule: keep changes that improve reproducibility, scenario clarity, or metric discipline

## Evaluator
- Command(s):
  - `cargo check --benches`
  - `cargo bench --bench baseline`
- Expected artifacts:
  - stable scenario-pack notes
  - documented metrics
  - rerun and capture policy
- Time budget: one benchmark-policy or scenario-pack refinement per cycle

## Keep / Revert Rule
- Keep if:
  - the cycle makes benchmark comparisons more reproducible or easier to interpret
- Revert if:
  - the cycle adds measurement surface area without improving stability or decision quality

## Promotion Gate
- Emit a spec once the benchmark harness, scenario pack, or result-capture format is bounded enough to implement directly.

## Stop Conditions
- the corpus or correctness lanes have not frozen a usable `v0` pack
- benchmark work drifts into algorithm selection instead of evaluator design
- noise policy cannot be stated clearly

## Emit spec if
- the first stable scenario-pack manifest is ready to implement
- the benchmark result format becomes stable enough for shared tooling
```

## Ledger
```md
# Loop Ledger -- benchmark-harness-foundation

Meta:
- Loop: benchmark-harness-foundation -- benchmark harness foundation
- Kind: explore
- Status: ready
- Mutable surfaces:
  - `Cargo.toml`
  - `benches/`
  - `docs/`
  - `loops/benchmark-harness-foundation/`
  - `scripts/`
- Resource locks:
  - none

## Current baseline
- `C001` defined the `v0` benchmark policy in `docs/benchmark-harness-v0.md`
- `benchmark-report-schema-v0` now materializes the canonical BFS report at `artifacts/benchmark-reports/bfs-scenario-pack-v0-alpha.json`
- `algorithm-comparison-benchmark-v0` now materializes the paired BFS/A* reports on the same frozen `v0` pack
- `C004` keeps and closes `benchmark-portfolio-summary-v0` through `loops/benchmark-harness-foundation/artifacts/C004-benchmark-portfolio-summary-keep.md`
- `C005` keeps the canonical weighted portfolio summary artifact through `loops/benchmark-harness-foundation/artifacts/C005-weighted-portfolio-summary-keep.md`
- `C006` keeps and closes `benchmark-candidate-wave-reporting-v0` through `loops/benchmark-harness-foundation/artifacts/C006-benchmark-candidate-wave-reporting-keep.md`

## Best known result
- `C006`: the harness now has canonical pairwise, portfolio, and same-algorithm candidate-wave reporting surfaces without changing the benchmark-report schema

## Active hypothesis
- With candidate-wave reporting now canonical, the harness can stay idle until a later tuning wave proves that another reporting or capture bottleneck is real.

## In Flight
- none
  - Owner: unassigned
  - Target: none
  - Validation:
    - `cargo check --benches`
  - Started_at: pending

## Blocked
- (none)

## Next cycle
- Stay idle until candidate-wave use reveals another real reporting bottleneck or a later portfolio generalization is actually needed.

## Spec candidates
- `benchmark-portfolio-summary-v0`
  - Status: implemented
  - Location: `specs/benchmark-portfolio-summary-v0/`
  - Reason: the harness already had three canonical uniform reports on one frozen pack, so a durable portfolio summary artifact was the cleanest way to answer family-winner questions without changing the report schema
- `benchmark-candidate-wave-reporting-v0`
  - Status: implemented
  - Location: `specs/benchmark-candidate-wave-reporting-v0/`
  - Reason: the harness already preserved same-algorithm candidate reports from weighted tuning waves, so a narrow incumbent-versus-candidate reporting surface was the next reusable gap after pairwise and portfolio summaries landed
```

## State
```json
{
  "loop_id": "benchmark-harness-foundation",
  "kind": "explore",
  "status": "ready",
  "current_cycle": 9,
  "owner": "codex",
  "resource_locks": [],
  "created_at": "2026-03-11T13:27:04Z",
  "updated_at": "2026-03-13T11:31:56Z",
  "latest_baseline": {
    "status": "captured",
    "artifact": "loops/benchmark-harness-foundation/artifacts/C009-completion-report.json",
    "cycle_id": "C008"
  },
  "best_result": {
    "cycle_id": "C008",
    "summary": "Fixed the benchmark-harness fast gate so it now executes real reliability tests and rejects false-green zero-test `cargo test` passes."
  },
  "next_action": "Use the hardened evaluator and corrected benchmark-capture fast gate as the current benchmark-harness baseline, and stay idle until another reporting or capture bottleneck becomes concrete.",
  "active_cycle": {
    "cycle_id": "C009",
    "owner": "codex",
    "started_at": "2026-03-13T11:31:56Z",
    "packet_path": "/Users/bnomei/Sites/condor/loops/benchmark-harness-foundation/handoff.md",
    "report_path": "/Users/bnomei/Sites/condor/loops/benchmark-harness-foundation/artifacts/C009-completion-report.json"
  }
}
```

## Recent Results
```json
[
  {
    "loop_id": "benchmark-harness-foundation",
    "cycle_id": "C004",
    "kind": "explore",
    "status": "completed",
    "recommendation": "keep",
    "started_at": "2026-03-12T16:18:57Z",
    "completed_at": "2026-03-12T16:33:54Z",
    "owner": "codex",
    "hypothesis": "If the benchmark lane already has three canonical reports on the same frozen uniform pack, then the highest-leverage next harness packet is a durable portfolio summary artifact rather than another pairwise-only comparison or a fresh schema change.",
    "action_summary": "Validated and closed benchmark-portfolio-summary-v0, confirmed the shared report-support path and summary example already satisfy the packet, and regenerated the canonical three-algorithm portfolio summary artifact.",
    "mutable_surfaces": [
      "examples/",
      "artifacts/benchmark-reports/",
      "specs/",
      "loops/benchmark-harness-foundation/",
      "loops/_handoff.md",
      "specs/_handoff.md"
    ],
    "resource_locks": [],
    "baseline": {
      "value": 2,
      "unit": "paired-algorithm-reports",
      "source": "artifacts/benchmark-reports/bfs-scenario-pack-v0-alpha.json + artifacts/benchmark-reports/astar-scenario-pack-v0-alpha.json"
    },
    "candidate": {
      "value": 1,
      "unit": "canonical-three-algorithm-portfolio-summary"
    },
    "metrics": {
      "algorithm_count": 3,
      "scenario_count": 5,
      "family_count": 5,
      "astar_overall_wins": 4,
      "bfs_overall_wins": 1,
      "bidirectional_bfs_overall_wins": 0
    },
    "artifacts": {
      "cycle_report": "loops/benchmark-harness-foundation/artifacts/C004-benchmark-portfolio-summary-keep.md",
      "summary_example": "examples/summarize_benchmark_portfolio.rs",
      "support_module": "examples/support/benchmark_report_support.rs",
      "portfolio_summary": "artifacts/benchmark-reports/portfolio-summary-scenario-pack-v0-alpha.md",
      "tasks": "specs/benchmark-portfolio-summary-v0/tasks.md"
    },
    "emitted_spec": "benchmark-portfolio-summary-v0",
    "notes": [
      "No report-schema or scenario-pack change was needed because the shared report-support module already enforced comparability and correctness consistency.",
      "The harness lane now has a canonical uniform portfolio view, so later work can decide whether weighted summaries or candidate-wave reporting are the next bottleneck."
    ]
  },
  {
    "loop_id": "benchmark-harness-foundation",
    "cycle_id": "C005",
    "kind": "explore",
    "status": "completed",
    "recommendation": "keep",
    "started_at": "2026-03-12T16:37:06Z",
    "completed_at": "2026-03-12T16:53:54Z",
    "owner": "codex",
    "hypothesis": "If the uniform lane now has a canonical multi-algorithm portfolio summary and the weighted lane already has stable canonical AStar and Dijkstra reports on one frozen pack, then the next harness refill should track the equivalent weighted portfolio summary artifact instead of leaving weighted results in a pairwise-only view.",
    "action_summary": "Generated and tracked the canonical weighted portfolio summary artifact using the existing summary tool and the canonical weighted AStar and Dijkstra reports.",
    "mutable_surfaces": [
      "artifacts/benchmark-reports/",
      "loops/benchmark-harness-foundation/",
      "loops/_handoff.md"
    ],
    "resource_locks": [],
    "baseline": {
      "value": 1,
      "unit": "canonical-uniform-portfolio-summary",
      "source": "artifacts/benchmark-reports/portfolio-summary-scenario-pack-v0-alpha.md"
    },
    "candidate": {
      "value": 1,
      "unit": "canonical-weighted-portfolio-summary"
    },
    "metrics": {
      "algorithm_count": 2,
      "scenario_count": 6,
      "astar_overall_wins": 4,
      "dijkstra_overall_wins": 2,
      "path_cost_consistent_scenarios": 6
    },
    "artifacts": {
      "cycle_report": "loops/benchmark-harness-foundation/artifacts/C005-weighted-portfolio-summary-keep.md",
      "weighted_portfolio_summary": "artifacts/benchmark-reports/portfolio-summary-weighted-benchmark-pack-v0-alpha.md",
      "weighted_pairwise_compare": "artifacts/benchmark-reports/astar-vs-dijkstra-weighted-benchmark-pack-v0-alpha.md"
    },
    "emitted_spec": null,
    "notes": [
      "No code changes were needed because the existing portfolio summary tool is already pack-agnostic.",
      "The harness lane now has canonical portfolio views for both frozen packs, so candidate-wave reporting is the next likely harness bottleneck if the bakeoff resumes active tuning."
    ]
  },
  {
    "loop_id": "benchmark-harness-foundation",
    "cycle_id": "C006",
    "kind": "explore",
    "status": "completed",
    "recommendation": "keep",
    "started_at": "2026-03-12T16:59:49Z",
    "completed_at": "2026-03-12T17:03:55Z",
    "owner": "codex",
    "hypothesis": "If the harness already has canonical pairwise and portfolio reporting, but the repo preserves same-algorithm candidate reports from tuning waves, then the next harness packet should add a narrow candidate-wave surface rather than another summary artifact or a schema change.",
    "action_summary": "Emitted and implemented benchmark-candidate-wave-reporting-v0, added same-algorithm candidate-wave comparison tooling and tests, and generated the canonical weighted AStar alpha-versus-C039 candidate artifact.",
    "mutable_surfaces": [
      "examples/",
      "tests/",
      "artifacts/benchmark-reports/",
      "specs/",
      "loops/benchmark-harness-foundation/",
      "loops/pathfinding-algorithm-bakeoff/",
      "loops/_handoff.md",
      "specs/_handoff.md"
    ],
    "resource_locks": [],
    "baseline": {
      "value": 1,
      "unit": "canonical-weighted-portfolio-summary",
      "source": "artifacts/benchmark-reports/portfolio-summary-weighted-benchmark-pack-v0-alpha.md"
    },
    "candidate": {
      "value": 1,
      "unit": "canonical-candidate-wave-reporting-surface"
    },
    "metrics": {
      "scenario_count": 6,
      "candidate_faster_scenarios": 2,
      "baseline_faster_scenarios": 4,
      "path_cost_consistent_scenarios": 6
    },
    "artifacts": {
      "cycle_report": "loops/benchmark-harness-foundation/artifacts/C006-benchmark-candidate-wave-reporting-keep.md",
      "requirements": "specs/benchmark-candidate-wave-reporting-v0/requirements.md",
      "design": "specs/benchmark-candidate-wave-reporting-v0/design.md",
      "tasks": "specs/benchmark-candidate-wave-reporting-v0/tasks.md",
      "support_module": "examples/support/benchmark_report_support.rs",
      "candidate_wave_example": "examples/compare_candidate_benchmark_reports.rs",
      "candidate_wave_test": "tests/benchmark_candidate_wave_reporting_v0.rs",
      "candidate_wave_artifact": "artifacts/benchmark-reports/astar-weighted-benchmark-pack-v0-alpha-vs-c039-candidate.md"
    },
    "emitted_spec": "benchmark-candidate-wave-reporting-v0",
    "notes": [
      "The packet keeps the JSON report schema unchanged and preserves the existing pairwise and portfolio flows.",
      "Same-algorithm candidate-wave reporting is now canonical for preserved tuning waves, so the next harness cycle can stay idle until another reporting bottleneck becomes concrete."
    ]
  },
  {
    "loop_id": "benchmark-harness-foundation",
    "cycle_id": "C007",
    "kind": "explore",
    "status": "completed",
    "recommendation": "keep",
    "started_at": "2026-03-13T11:00:36Z",
    "completed_at": "2026-03-13T11:07:17Z",
    "owner": "codex",
    "hypothesis": "If the existing pairwise, portfolio, and candidate-wave reporting surfaces still cover the new continuous benchmark lane, then the highest-leverage C008 harness packet is repairing loop evaluator metric extraction so automation retains the actual Criterion evidence instead of empty measure counters.",
    "action_summary": "Patched `scripts/loop_eval.sh` to stage benchmark output in a temp file, parse Criterion's whitespace-separated microsecond timing triplets, reran `scripts/loop_eval.sh --loop benchmark-harness-foundation`, and confirmed the current continuous capture/comparison surfaces do not require another reporting packet.",
    "mutable_surfaces": [
      "scripts/"
    ],
    "resource_locks": [],
    "baseline": {
      "value": 0,
      "unit": "normalized-criterion-metrics",
      "source": "`scripts/loop_eval.sh --loop benchmark-harness-foundation` before the fix emitted `measure_output_lines=0`, `measure_output_bytes=0`, and no `criterion_*` metrics because the parser consumed stdin incorrectly and did not recognize Criterion's output format"
    },
    "candidate": {
      "value": 3,
      "unit": "normalized-criterion-metrics"
    },
    "metrics": {
      "fast_gates_passed": 2,
      "measure_output_lines": 25,
      "measure_output_bytes": 1684,
      "criterion_lower_ns": 425760.0,
      "criterion_point_ns": 430900.0,
      "criterion_upper_ns": 438080.0,
      "continuous_capture_tests_passed": 3,
      "continuous_comparison_tests_passed": 1,
      "cargo_fmt_passed": true,
      "cargo_clippy_passed": true
    },
    "artifacts": {
      "loop_evaluator": "scripts/loop_eval.sh",
      "runner_config": "loops/benchmark-harness-foundation/runner.json",
      "continuous_capture_test": "tests/continuous_benchmark_capture_v0.rs",
      "continuous_comparison_test": "tests/continuous_benchmark_comparison_v0.rs"
    },
    "emitted_spec": null,
    "notes": [
      "C008 found two concrete evaluator parser defects: the measurement parser was fed by a heredoc instead of the benchmark output stream, and the Criterion timing regex only handled comma-separated ASCII `us` units rather than the whitespace-separated microsecond form Criterion actually prints.",
      "After the fix, the loop-local evaluator emitted non-empty measurement counters plus normalized timing metrics (`criterion_lower_ns`, `criterion_point_ns`, `criterion_upper_ns`) on the canonical benchmark-harness smoke run.",
      "`cargo test --test continuous_benchmark_capture_v0 -- --nocapture` and `cargo test --test continuous_benchmark_comparison_v0 -- --nocapture` both passed, which is enough evidence that the current harness surfaces still extend across the continuous polygon pack without another reporting packet.",
      "`cargo fmt --all`, `cargo clippy --all-targets --all-features -- -D warnings`, and `scripts/loop_eval.sh --loop benchmark-harness-foundation` all passed."
    ]
  },
  {
    "loop_id": "benchmark-harness-foundation",
    "cycle_id": "C008",
    "kind": "explore",
    "status": "completed",
    "recommendation": "keep",
    "started_at": "2026-03-13T11:17:42Z",
    "completed_at": "2026-03-13T11:22:21Z",
    "owner": "codex",
    "hypothesis": "If the benchmark-harness evaluator targets the actual benchmark-capture integration test and refuses zero-test `cargo test` gates, loop automation will stop reporting false-green validation without needing any new reporting surface.",
    "action_summary": "Updated `scripts/loop_eval.sh` to capture fast-gate output, count executed tests for `cargo test` gates, and fail when a gate runs zero tests; corrected `loops/benchmark-harness-foundation/runner.json` to invoke `benchmark_capture_reliability_v0` as an integration test target; reran the loop evaluator; and revalidated the continuous capture/comparison tests to confirm no broader harness refill is needed.",
    "mutable_surfaces": [
      "scripts/",
      "loops/benchmark-harness-foundation/"
    ],
    "resource_locks": [],
    "baseline": {
      "value": 0,
      "unit": "benchmark-reliability-tests-executed",
      "source": "Before this cycle, `scripts/loop_eval.sh --loop benchmark-harness-foundation` accepted `cargo test benchmark_capture_reliability_v0 -- --nocapture` even though that gate compiled the suite and executed `0` tests."
    },
    "candidate": {
      "value": 2,
      "unit": "benchmark-reliability-tests-executed"
    },
    "metrics": {
      "fast_gates_passed": 2,
      "benchmark_capture_reliability_tests_passed": 2,
      "continuous_capture_tests_passed": 3,
      "continuous_comparison_tests_passed": 1,
      "measure_output_lines": 26,
      "measure_output_bytes": 1695,
      "criterion_lower_ns": 419690.0,
      "criterion_point_ns": 421650.0,
      "criterion_upper_ns": 424170.0,
      "cargo_fmt_passed": true,
      "cargo_clippy_passed": true
    },
    "artifacts": {
      "loop_evaluator": "scripts/loop_eval.sh",
      "runner_config": "loops/benchmark-harness-foundation/runner.json",
      "benchmark_capture_reliability_test": "tests/benchmark_capture_reliability_v0.rs",
      "continuous_capture_test": "tests/continuous_benchmark_capture_v0.rs",
      "continuous_comparison_test": "tests/continuous_benchmark_comparison_v0.rs",
      "continuous_comparison_artifact": "artifacts/benchmark-reports/visibility-graph-vs-topological-fracture-search-polygon-scene-pack-v0-alpha.md"
    },
    "emitted_spec": null,
    "notes": [
      "The prior fast gate command was a false-green path: it compiled successfully but executed zero tests, so the evaluator now fails that class of `cargo test` gate instead of silently accepting it.",
      "After the fix, `scripts/loop_eval.sh --loop benchmark-harness-foundation` passed both fast gates, ran `2` benchmark-capture reliability tests, and emitted non-empty Criterion metrics on the canonical smoke benchmark.",
      "`cargo test --test continuous_benchmark_capture_v0 -- --nocapture` passed `3` tests and `cargo test --test continuous_benchmark_comparison_v0 -- --nocapture` passed `1`, which is enough evidence that the existing pairwise and portfolio reporting surfaces still cover the continuous polygon lane without a new harness packet.",
      "The loop ledger remains directionally correct: this was a narrow evaluator-hardening cycle, not evidence of a new reporting or capture bottleneck.",
      "The checked-in loop state still points at a non-existent `C008-completion-report.json`; wrapper-owned state ingestion should refresh the latest baseline to this C009 report path without manual control-plane edits."
    ]
  }
]
```

## Completion Report Fields
- `recommendation`: one of `keep`, `revert`, `blocked`, or `emit-spec`
- `summary`: short best-result summary for `state.json`
- `hypothesis`: bounded cycle hypothesis
- `action_summary`: what changed or what decision was made
- `mutable_surfaces`: repo-relative surfaces touched or intentionally considered mutable
- `resource_locks`: any locks needed or held; use `[]` when none
- `baseline`: `{"value": ..., "unit": "...", "source": "..."}`
- `candidate`: `{"value": ..., "unit": "..."}`
- `metrics`: array of `{"key": "...", "value": ...}` entries; the wrapper will normalize it back to the repo's flat metric map
- `artifacts`: array of `{"key": "...", "path": "..."}` entries; the wrapper will normalize it back to the repo's artifact map
- `emitted_spec`: spec id string or `null`
- `notes`: concise evidence notes
- Required `state_updates`: return `null` when there are no wrapper-owned updates
- If `state_updates` is an object, include `status`, `next_action`, and `latest_baseline`
- Use `null` for unchanged `state_updates` fields
- If `latest_baseline` is present, include `status`, `artifact`, and `cycle_id`; use `null` for `cycle_id` if the wrapper should fill the current cycle id automatically

## Lease Rules
- Advance one bounded cycle only.
- Use `scripts/loop_eval.sh --loop benchmark-harness-foundation` for repo validation.
- Do not update `loops/_handoff.md`, `specs/_handoff.md`, any `state.json`, or any `results.jsonl` directly.
- Keep `loops/` and `specs/` as the only control plane. Do not create side ledgers.
- If the loop is paused or blocked, preserve that state unless the human explicitly resumed it and the wrapper invocation allows it.
