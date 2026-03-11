# C005 A* Tie-Break Keep

Captured for `pathfinding-algorithm-bakeoff/C005`.

## Hypothesis

Tie-breaking equal `f` scores toward lower remaining heuristic would reduce A*
frontier overhead enough to improve the current losing corpus cases without
breaking correctness.

## Validation

- `cargo test`
- `cargo check --benches`
- `cargo bench --bench baseline`
- `cargo run --example capture_benchmark_report -- bfs artifacts/benchmark-reports/bfs-scenario-pack-v0-alpha.json`
- `cargo run --example capture_benchmark_report -- astar artifacts/benchmark-reports/astar-scenario-pack-v0-alpha.json`
- `cargo run --example compare_benchmark_reports -- artifacts/benchmark-reports/bfs-scenario-pack-v0-alpha.json artifacts/benchmark-reports/astar-scenario-pack-v0-alpha.json artifacts/benchmark-reports/bfs-vs-astar-scenario-pack-v0-alpha.md`
- `cargo fmt --all`
- `cargo clippy --all-targets --all-features -- -D warnings`

## Results

| Scenario | A* before (us) | A* after (us) | Change | A* visited before | A* visited after |
| --- | ---: | ---: | ---: | ---: | ---: |
| `corpus-density-96` | `178.71` | `16.52` | `0.09x` | `1653` | `191` |
| `corpus-rooms-84x60` | `274.06` | `381.27` | `1.39x` | `4520` | `4000` |
| `corpus-warehouse-96x64` | `396.89` | `14.50` | `0.04x` | `5304` | `159` |
| `corpus-gap-wall-128` | `916.98` | `26.94` | `0.03x` | `12161` | `255` |
| `stress-comb-80x48` | `6.61` | `6.81` | `1.03x` | `80` | `80` |

## Observations

- Correctness stayed intact on the starter fixture pack and the canonical report still shows matching `path_cost` against BFS on every benchmark scenario.
- The tie-break change is a clear keep overall: four of five scenarios are now A* runtime wins against BFS, and three of those wins are dramatic.
- `corpus-rooms-84x60` is the remaining regression. Even there, visited nodes improved, so the next problem is not search breadth first; it is the cost of the current frontier/heap behavior on that structure.
- `corpus-warehouse-96x64` and `corpus-gap-wall-128` flipped from large A* losses to large wins, which means the tie-break policy was materially controlling frontier shape on structured maps.

## Decision

- Keep the tie-break change.
- Update the canonical `astar` artifact and the direct `bfs-vs-astar` comparison artifact.
- Run the next cycle against `corpus-rooms-84x60` first to understand why reduced visited nodes still produce slower runtime there.
