# C009 Indexed Frontier Revert

Captured for `pathfinding-algorithm-bakeoff/C009`.

## Hypothesis

Replacing the duplicate-entry `BinaryHeap` with a duplicate-suppressing indexed
frontier would remove stale pops on `corpus-rooms-84x60` and recover the
remaining rooms regression without giving back the broader wins from the kept
`C006` state.

## Validation

- `cargo fmt --all`
- `cargo test`
- `cargo check --benches`
- `cargo bench --bench baseline`
- `cargo run --example capture_benchmark_report -- bfs loops/pathfinding-algorithm-bakeoff/artifacts/C009-bfs-candidate.json`
- `cargo run --example capture_benchmark_report -- astar loops/pathfinding-algorithm-bakeoff/artifacts/C009-astar-candidate.json`
- `cargo run --example compare_benchmark_reports -- loops/pathfinding-algorithm-bakeoff/artifacts/C009-bfs-candidate.json loops/pathfinding-algorithm-bakeoff/artifacts/C009-astar-candidate.json loops/pathfinding-algorithm-bakeoff/artifacts/C009-bfs-vs-astar-candidate.md`
- `cargo run --example inspect_astar_rooms -- corpus-rooms-84x60 loops/pathfinding-algorithm-bakeoff/artifacts/C009-astar-corpus-rooms-84x60-diagnostics.md`
- `cargo run --example inspect_astar_rooms -- corpus-warehouse-96x64 loops/pathfinding-algorithm-bakeoff/artifacts/C009-astar-corpus-warehouse-96x64-diagnostics.md`
- `cargo clippy --all-targets --all-features -- -D warnings`

## Results

| Scenario | A* kept baseline (us) | A* candidate (us) | Change | A* visited kept | A* visited candidate |
| --- | ---: | ---: | ---: | ---: | ---: |
| `corpus-density-96` | `14.24` | `25.48` | `1.79x` | `191` | `191` |
| `corpus-rooms-84x60` | `356.69` | `346.75` | `0.97x` | `4000` | `4000` |
| `corpus-warehouse-96x64` | `13.16` | `19.65` | `1.49x` | `159` | `159` |
| `corpus-gap-wall-128` | `25.63` | `37.78` | `1.47x` | `255` | `255` |
| `stress-comb-80x48` | `6.23` | `9.96` | `1.60x` | `80` | `80` |

## Rooms Diagnostic Delta

| Metric | Kept baseline | Indexed frontier candidate |
| --- | ---: | ---: |
| Stale pops skipped | `1854` | `0` |
| Frontier pops | `5854` | `4000` |
| Peak frontier len | `722` | `105` |
| Rooms slope (us) | `356.69` | `346.75` |

## Observations

- The candidate did exactly what `C008` said it should on the raw churn counters: it removed stale pops entirely and collapsed the rooms frontier peak from `722` to `105`.
- That benefit was not large enough to matter at the wave level. Rooms improved by only about `10` microseconds while every current A* win lane regressed materially.
- Visited-node counts stayed unchanged on all five scenarios, so this experiment confirms that duplicate suppression alone does not address the underlying rooms breadth problem. It also shows that the custom frontier bookkeeping is more expensive than the duplicate heap behavior it replaces on the fast-path scenarios.

## Decision

- Revert the indexed frontier candidate.
- Keep the `C006` search policy as the best known result.
- Keep the new diagnostics tooling from `C008`.
- Run `C010` by instrumenting equal-`f` expansion behavior on rooms and a winning structured control so the next A* change targets breadth reduction instead of frontier storage alone.
