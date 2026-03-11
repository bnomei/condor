# Loop Ledger -- pathfinding-algorithm-bakeoff

Meta:
- Loop: pathfinding-algorithm-bakeoff -- pathfinding algorithm bake-off
- Kind: explore
- Status: ready
- Mutable surfaces:
  - `Cargo.toml`
  - `README.md`
  - `benches/`
  - `src/`
  - `docs/`
  - `loops/pathfinding-algorithm-bakeoff/`
- Resource locks:
  - none

## Current baseline
- `C002` captured the first manifest-backed BFS baseline across the `v0` scenario pack in `loops/pathfinding-algorithm-bakeoff/artifacts/C002-bfs-baseline-v0.md`
- `C004` now adds the first direct BFS-vs-A* comparison artifact in `loops/pathfinding-algorithm-bakeoff/artifacts/C004-bfs-vs-astar-v0.md`
- `C005` keeps the first A* tie-break tuning change in `loops/pathfinding-algorithm-bakeoff/artifacts/C005-astar-tiebreak-keep.md`
- `C006` keeps the goal-directed neighbor-order change in `loops/pathfinding-algorithm-bakeoff/artifacts/C006-astar-neighbor-order-keep.md`
- `C007` reverts the alternate equal-`f` tie-break experiment in `loops/pathfinding-algorithm-bakeoff/artifacts/C007-astar-tiebreak-revert.md`
- `C008` keeps the A* diagnostics tooling after confirming that the rooms case has heavy stale-pop churn in `loops/pathfinding-algorithm-bakeoff/artifacts/C008-astar-frontier-diagnostics-keep.md`
- `C009` reverts the indexed-frontier candidate after it reduced stale pops but regressed the broader benchmark wave in `loops/pathfinding-algorithm-bakeoff/artifacts/C009-indexed-frontier-revert.md`
- `C010` keeps the equal-`f` plateau diagnostics after showing that warehouse is a winning one-band plateau while rooms spreads work across many `f` levels in `loops/pathfinding-algorithm-bakeoff/artifacts/C010-equal-f-plateau-diagnostics-keep.md`
- `C011` keeps the heuristic-slack diagnostics after showing that the warehouse control stays exact-heuristic while rooms is overwhelmingly high-slack in `loops/pathfinding-algorithm-bakeoff/artifacts/C011-heuristic-slack-bands-keep.md`
- `C012` keeps `BidirectionalBfs` as a measured portfolio baseline after the first three-algorithm wave showed that it improves on `Bfs` in several slices but does not displace the kept `AStar` default in the frozen pack in `loops/pathfinding-algorithm-bakeoff/artifacts/C012-bidirectional-bfs-first-wave-keep.md`
- `C013` keeps the next-candidate selection cycle and emits `jump-point-search-v0` after comparing Jump Point Search against bidirectional A* as the next specialized uniform-cost grid packet in `loops/pathfinding-algorithm-bakeoff/artifacts/C013-next-grid-candidate-selection-keep.md`
- `C014` keeps the 4-connected feasibility refinement and emits `rectangular-symmetry-reduction-v0` as the preferred next bounded packet for the current rooms-heavy 4-way contract in `loops/pathfinding-algorithm-bakeoff/artifacts/C014-4-connected-symmetry-reduction-spec-keep.md`

## Best known result
- `C006`: A* now has kept tie-break and neighbor-order improvements; it still wins runtime on four of five scenarios, and the rooms case improved modestly without new regressions

## Active hypothesis
- The next leverage is testing whether 4-connected symmetry reduction can preserve the kept A* wins while producing materially different behavior on the current rooms-heavy loss without requiring an 8-way movement model.

## In Flight
- (none)

## Blocked
- (none)

## Next cycle
- Implement `rectangular-symmetry-reduction-v0`, then compare it against the kept BFS, A*, and bidirectional-BFS baselines on the frozen `v0` scenario pack.

## Spec candidates
- `rectangular-symmetry-reduction-v0`
  - Status: emitted
  - Location: `specs/rectangular-symmetry-reduction-v0/`
  - Reason: primary-source review shows a cleaner fit with the current 4-connected rooms/corridors contract than direct Jump Point Search implementation
- `jump-point-search-v0`
  - Status: emitted
  - Location: `specs/jump-point-search-v0/`
  - Reason: it remains in the documented design space, but implementation is now deferred because the current 4-way contract makes it a higher-risk next packet than 4-connected symmetry reduction
