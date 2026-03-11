# C012 Bidirectional BFS First Wave Keep

Captured for `pathfinding-algorithm-bakeoff/C012`.

## Hypothesis

If the remaining rooms loss reflects a poor match between Manhattan-guided A*
and some map families, then adding a non-heuristic alternate algorithm should
either improve those slices directly or at least sharpen the comparison signal
for what kind of next algorithm is actually worth trying.

## Validation

- `cargo test`
- `cargo check --benches`
- `cargo bench --bench baseline`
- `cargo run --example capture_benchmark_report -- bfs artifacts/benchmark-reports/bfs-scenario-pack-v0-alpha.json`
- `cargo run --example capture_benchmark_report -- astar artifacts/benchmark-reports/astar-scenario-pack-v0-alpha.json`
- `cargo run --example capture_benchmark_report -- bidirectional-bfs artifacts/benchmark-reports/bidirectional-bfs-scenario-pack-v0-alpha.json`
- `cargo run --example compare_benchmark_reports -- artifacts/benchmark-reports/bfs-scenario-pack-v0-alpha.json artifacts/benchmark-reports/bidirectional-bfs-scenario-pack-v0-alpha.json artifacts/benchmark-reports/bfs-vs-bidirectional-bfs-scenario-pack-v0-alpha.md`
- `cargo run --example compare_benchmark_reports -- artifacts/benchmark-reports/astar-scenario-pack-v0-alpha.json artifacts/benchmark-reports/bidirectional-bfs-scenario-pack-v0-alpha.json artifacts/benchmark-reports/astar-vs-bidirectional-bfs-scenario-pack-v0-alpha.md`
- `cargo fmt --all`
- `cargo clippy --all-targets --all-features -- -D warnings`

## Results

| Scenario | BFS (us) | A* (us) | Bidirectional BFS (us) | Fastest |
| --- | ---: | ---: | ---: | --- |
| `corpus-density-96` | `254.39` | `14.68` | `227.37` | `A*` |
| `corpus-rooms-84x60` | `132.73` | `356.39` | `138.64` | `Bfs` |
| `corpus-warehouse-96x64` | `149.35` | `14.11` | `161.09` | `A*` |
| `corpus-gap-wall-128` | `440.64` | `22.71` | `355.21` | `A*` |
| `stress-comb-80x48` | `60.60` | `6.23` | `39.77` | `A*` |

## Observations

- Path-cost consistency stayed intact across the whole pack: the pairwise report
  flow confirms matching results on `5/5` scenarios.
- `BidirectionalBfs` materially improves on plain `Bfs` for density,
  chokepoint, and comb cases, which makes it a useful alternate baseline inside
  the portfolio.
- `BidirectionalBfs` does not become the fastest overall algorithm on any
  scenario in the current frozen pack. `A*` still owns `4/5` scenarios and
  `Bfs` stays best on the rooms slice.
- That means `C011` was directionally right about heuristic misalignment being
  real, but plain bidirectional search is not enough to replace the kept `A*`
  default or beat `Bfs` on rooms.

## Decision

- Keep `BidirectionalBfs` as a measured portfolio algorithm and future
  comparison anchor.
- Close `bidirectional-bfs-v0` as implemented and validated.
- Stop treating plain bidirectional search as the likely end-state fix for the
  rooms slice.
- Use the next bounded packet to reduce correctness friction for future
  algorithms, then return to the bakeoff with a more specialized candidate.
