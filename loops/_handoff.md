# Loop handoff

Last updated: 2026-03-11T15:11:13Z

## Current focus
- `pathfinding-algorithm-bakeoff`: `C008` kept the new A* diagnostics tooling, `C009` reverted the indexed-frontier candidate, and `C010` is the next ready rooms-focused instrumentation pass
- `benchmark-harness-foundation`: `algorithm-comparison-benchmark-v0` is implemented and the canonical BFS/A* reports now exist side by side
- `correctness-oracle-matrix`: `correctness-fixture-pack-v0` is implemented; the next clean emitted spec is `path-validation-helpers-v0`
- `map-corpus-excavation`: the next bounded follow-up is choosing whether to emit a broader fixture-manifest packet beyond the scenario pack
- Execution mode: adaptive

## Reservations
- (none)

## Active loops
- `map-corpus-excavation`: ready; C001 closed with `docs/map-corpus-v0.md`
- `correctness-oracle-matrix`: ready; C001 closed with `docs/correctness-oracle-v0.md`
- `benchmark-harness-foundation`: ready; the benchmark lane now supports side-by-side BFS/A* capture on the frozen `v0` pack
- `pathfinding-algorithm-bakeoff`: ready; `C008` and `C009` are closed and `C010` is the next ready cycle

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
- `docs/map-corpus-v0.md` is the first concrete loop artifact and should be treated as the current corpus baseline.
- `docs/correctness-oracle-v0.md` is the current correctness baseline for all future algorithm and benchmark work.
- `docs/benchmark-harness-v0.md` is the current benchmark baseline and includes the bootstrap Criterion measurement for `bfs/128x128-gap-wall`.
- `fixtures/benchmark_scenario_pack_v0.toml` is the current manifest-backed scenario pack baseline for benchmark work.
- `loops/pathfinding-algorithm-bakeoff/artifacts/C002-bfs-baseline-v0.md` is the first manifest-backed BFS comparison artifact and should be treated as the current bakeoff baseline.
- `artifacts/benchmark-reports/bfs-scenario-pack-v0-alpha.json` is the first canonical machine-readable benchmark artifact and should be treated as the current report baseline for future algorithm comparisons.
- `src/algorithms/astar.rs` is the first alternate algorithm implementation and is validated through the shared correctness fixture pack.
- `artifacts/benchmark-reports/astar-scenario-pack-v0-alpha.json` is the first canonical A* report artifact on the same frozen pack and schema.
- `loops/pathfinding-algorithm-bakeoff/artifacts/C004-bfs-vs-astar-v0.md` is the first direct comparison summary and points to A* tuning as the next loop target.
- `loops/pathfinding-algorithm-bakeoff/artifacts/C005-astar-tiebreak-keep.md` captures the kept A* tie-break experiment and narrows the next loop to `corpus-rooms-84x60`.
- `loops/pathfinding-algorithm-bakeoff/artifacts/C006-astar-neighbor-order-keep.md` captures the kept neighbor-order experiment and narrows the next loop to equal-`f` comparator behavior.
- `loops/pathfinding-algorithm-bakeoff/artifacts/C007-astar-tiebreak-revert.md` captures the reverted equal-`f` experiment and points the next loop at frontier instrumentation.
- `loops/pathfinding-algorithm-bakeoff/artifacts/C008-astar-frontier-diagnostics-keep.md` captures the kept diagnostics packet and shows that rooms has materially more stale-pop churn than the warehouse control.
- `loops/pathfinding-algorithm-bakeoff/artifacts/C009-indexed-frontier-revert.md` captures the reverted indexed-frontier packet and shows that churn removal alone is not enough to beat the kept `C006` state.
- `examples/inspect_astar_rooms.rs` is now the reusable diagnostics entry point for scenario-level A* inspection work.
