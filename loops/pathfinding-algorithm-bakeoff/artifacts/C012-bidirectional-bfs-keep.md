# C012 Bidirectional BFS Keep

Captured for `pathfinding-algorithm-bakeoff/C012`.

## Hypothesis

Once the rooms slice is proven to be overwhelmingly high-slack under
Manhattan-guided A*, a bidirectional BFS candidate should provide a meaningful
non-heuristic comparison point on the same frozen scenario pack.

## Validation

- `cargo fmt --all`
- `cargo test`
- `cargo check --benches`
- `cargo bench --bench baseline`
- `cargo run --example capture_benchmark_report -- bfs artifacts/benchmark-reports/bfs-scenario-pack-v0-alpha.json`
- `cargo run --example capture_benchmark_report -- astar artifacts/benchmark-reports/astar-scenario-pack-v0-alpha.json`
- `cargo run --example capture_benchmark_report -- bidirectional-bfs artifacts/benchmark-reports/bidirectional-bfs-scenario-pack-v0-alpha.json`
- `cargo run --example compare_benchmark_reports -- artifacts/benchmark-reports/bfs-scenario-pack-v0-alpha.json artifacts/benchmark-reports/bidirectional-bfs-scenario-pack-v0-alpha.json artifacts/benchmark-reports/bfs-vs-bidirectional-bfs-scenario-pack-v0-alpha.md`
- `cargo run --example compare_benchmark_reports -- artifacts/benchmark-reports/astar-scenario-pack-v0-alpha.json artifacts/benchmark-reports/bidirectional-bfs-scenario-pack-v0-alpha.json artifacts/benchmark-reports/astar-vs-bidirectional-bfs-scenario-pack-v0-alpha.md`
- `cargo clippy --all-targets --all-features -- -D warnings`

## Results

| Comparison | Faster on | Slower on | Key win |
| --- | ---: | ---: | --- |
| `BidirectionalBfs` vs `Bfs` | `3/5` | `2/5` | beats BFS on density, chokepoint, and comb |
| `BidirectionalBfs` vs `AStar` | `1/5` | `4/5` | beats A* on `corpus-rooms-84x60` (`138.64 us` vs `356.39 us`) |

## Observations

- `BidirectionalBfs` is the first alternate algorithm that decisively wins the
  rooms slice without relying on heuristics.
- The same-run reports confirm that A* remains the overall leader on the other
  four scenarios.
- Path-cost consistency stays intact across all comparisons.

## Decision

- Keep `BidirectionalBfs` in the repo and in the shared benchmark/report lane.
- Treat the portfolio as more informative now:
  - A* is still the overall fast baseline on the frozen `v0` pack
  - `BidirectionalBfs` is the current leader on the rooms slice
- Use the next loop cycle to decide whether to explore portfolio selection or a
  fourth algorithm candidate.
