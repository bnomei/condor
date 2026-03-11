# C007 A* Equal-F Tie-Break Revert

Captured for `pathfinding-algorithm-bakeoff/C007`.

## Hypothesis

Reversing the equal-`f` tie-break to prefer higher heuristic / lower path-cost
ties would improve the remaining `corpus-rooms-84x60` regression without giving
back the larger wins from the kept `C005` and `C006` changes.

## Validation

- `cargo fmt --all`
- `cargo test`
- `cargo check --benches`
- `cargo bench --bench baseline`
- `cargo run --example capture_benchmark_report -- bfs loops/pathfinding-algorithm-bakeoff/artifacts/C007-bfs-candidate.json`
- `cargo run --example capture_benchmark_report -- astar loops/pathfinding-algorithm-bakeoff/artifacts/C007-astar-candidate.json`
- `cargo run --example compare_benchmark_reports -- loops/pathfinding-algorithm-bakeoff/artifacts/C007-bfs-candidate.json loops/pathfinding-algorithm-bakeoff/artifacts/C007-astar-candidate.json loops/pathfinding-algorithm-bakeoff/artifacts/C007-bfs-vs-astar-candidate.md`
- `cargo clippy --all-targets --all-features -- -D warnings`

## Results

| Scenario | A* kept baseline (us) | A* candidate (us) | Change | A* visited kept | A* visited candidate |
| --- | ---: | ---: | ---: | ---: | ---: |
| `corpus-density-96` | `14.24` | `138.07` | `9.70x` | `191` | `1653` |
| `corpus-rooms-84x60` | `356.69` | `195.40` | `0.55x` | `4000` | `4520` |
| `corpus-warehouse-96x64` | `13.16` | `305.93` | `23.25x` | `159` | `5304` |
| `corpus-gap-wall-128` | `25.63` | `766.86` | `29.92x` | `255` | `12161` |
| `stress-comb-80x48` | `6.23` | `5.87` | `0.94x` | `80` | `80` |

## Observations

- The candidate did what the audit predicted on the rooms case, but it did so by effectively undoing the kept breadth reductions on density, warehouse, and chokepoint.
- The comparison wave fell back to only two A* runtime wins out of five, which is materially worse than the kept `C006` state.
- The visited-node counts make the failure mode clear: the reversed tie-break re-expanded A* back toward the old broad search profile on the structured maps where the kept policy was already winning.

## Decision

- Revert the equal-`f` tie-break change.
- Keep the `C006` state as the active baseline.
- Run the next cycle by instrumenting frontier churn and stale-pop behavior on the rooms case before attempting another comparator or storage change.
