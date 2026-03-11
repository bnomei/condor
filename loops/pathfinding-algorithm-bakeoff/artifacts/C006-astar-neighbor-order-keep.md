# C006 A* Neighbor-Order Keep

Captured for `pathfinding-algorithm-bakeoff/C006`.

## Hypothesis

Goal-directed neighbor expansion inside A* would improve the remaining
`corpus-rooms-84x60` regression without giving back the broader wins from the
kept tie-break change.

## Validation

- `cargo fmt --all`
- `cargo test`
- `cargo check --benches`
- `cargo bench --bench baseline`
- `cargo run --example capture_benchmark_report -- bfs artifacts/benchmark-reports/bfs-scenario-pack-v0-alpha.json`
- `cargo run --example capture_benchmark_report -- astar artifacts/benchmark-reports/astar-scenario-pack-v0-alpha.json`
- `cargo run --example compare_benchmark_reports -- artifacts/benchmark-reports/bfs-scenario-pack-v0-alpha.json artifacts/benchmark-reports/astar-scenario-pack-v0-alpha.json artifacts/benchmark-reports/bfs-vs-astar-scenario-pack-v0-alpha.md`
- `cargo clippy --all-targets --all-features -- -D warnings`

## Results

| Scenario | A* before (us) | A* after (us) | Change | A* visited before | A* visited after |
| --- | ---: | ---: | ---: | ---: | ---: |
| `corpus-density-96` | `16.52` | `14.24` | `0.86x` | `191` | `191` |
| `corpus-rooms-84x60` | `381.27` | `356.69` | `0.94x` | `4000` | `4000` |
| `corpus-warehouse-96x64` | `14.50` | `13.16` | `0.91x` | `159` | `159` |
| `corpus-gap-wall-128` | `26.94` | `25.63` | `0.95x` | `255` | `255` |
| `stress-comb-80x48` | `6.81` | `6.23` | `0.91x` | `80` | `80` |

## Observations

- The change is a keep: it improved runtime on all five scenarios and preserved the same path-cost consistency against BFS.
- The target case improved, but only modestly. `corpus-rooms-84x60` remains slower than BFS by a wide margin despite the better neighbor order.
- Because visited nodes stayed unchanged across the whole pack, this cycle points at frontier ordering and stale-heap behavior rather than breadth reduction.
- The rooms generator still misaligns the Manhattan heuristic with the true corridor structure, so tie-breaking remains the next highest-leverage knob.

## Decision

- Keep the goal-directed neighbor-order change.
- Run the next cycle by changing only the equal-`f` tie-break policy to test whether rooms benefits from preferring higher heuristic / lower path-cost ties instead.
