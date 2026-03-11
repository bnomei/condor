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

## Best known result
- `C006`: A* now has kept tie-break and neighbor-order improvements; it still wins runtime on four of five scenarios, and the rooms case improved modestly without new regressions

## Active hypothesis
- The rooms loss is not explained by stale-pop churn alone: removing duplicate frontier entries helps the raw counters but does not recover enough runtime, so the next leverage is reducing rooms breadth inside the existing heap policy rather than changing frontier storage again.

## In Flight
- (none)

## Blocked
- (none)

## Next cycle
- `C010`
  - Target: instrument equal-`f` expansion breadth on `corpus-rooms-84x60` and compare it with a winning structured control before attempting another A* tie-break or heuristic adjustment
  - Why next: `C008` showed real rooms churn, and `C009` proved that removing churn alone is not enough
  - Validation:
    - `cargo test`
    - `cargo check --benches`
    - `cargo run --example inspect_astar_rooms -- corpus-rooms-84x60`
    - `cargo fmt --all`
    - `cargo clippy --all-targets --all-features -- -D warnings`

## Spec candidates
- (none)
