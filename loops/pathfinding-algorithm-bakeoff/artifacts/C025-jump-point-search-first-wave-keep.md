# C025 Jump Point Search First Wave Keep

Captured for `pathfinding-algorithm-bakeoff/C025`.

## Hypothesis

If a narrowed 4-way jump-point style pruning packet can preserve the current
shortest-path contract while skipping corridor interiors, then it should add a
useful online-pruning baseline to the portfolio and beat plain frontier
expansion on most frozen-pack slices without preprocessing.

## Validation

- `cargo fmt --all`
- `cargo test`
- `cargo check --benches`
- `cargo clippy --all-targets --all-features -- -D warnings`
- `cargo bench --bench baseline`
- `cargo run --example capture_benchmark_report -- jump-point-search artifacts/benchmark-reports/jump-point-search-scenario-pack-v0-alpha.json`
- `cargo run --example capture_benchmark_report -- astar artifacts/benchmark-reports/astar-scenario-pack-v0-alpha.json`
- `cargo run --example capture_benchmark_report -- rectangular-symmetry-reduction artifacts/benchmark-reports/rectangular-symmetry-reduction-scenario-pack-v0-alpha.json`
- `cargo bench --bench baseline 'bfs/'`
- `cargo run --example capture_benchmark_report -- bfs artifacts/benchmark-reports/bfs-scenario-pack-v0-alpha.json`
- `cargo run --example capture_benchmark_report -- bidirectional-bfs artifacts/benchmark-reports/bidirectional-bfs-scenario-pack-v0-alpha.json`
- `target/debug/examples/compare_benchmark_reports artifacts/benchmark-reports/jump-point-search-scenario-pack-v0-alpha.json artifacts/benchmark-reports/bfs-scenario-pack-v0-alpha.json artifacts/benchmark-reports/jump-point-search-vs-bfs-scenario-pack-v0-alpha.md`
- `target/debug/examples/compare_benchmark_reports artifacts/benchmark-reports/jump-point-search-scenario-pack-v0-alpha.json artifacts/benchmark-reports/astar-scenario-pack-v0-alpha.json artifacts/benchmark-reports/jump-point-search-vs-astar-scenario-pack-v0-alpha.md`
- `target/debug/examples/compare_benchmark_reports artifacts/benchmark-reports/jump-point-search-scenario-pack-v0-alpha.json artifacts/benchmark-reports/bidirectional-bfs-scenario-pack-v0-alpha.json artifacts/benchmark-reports/jump-point-search-vs-bidirectional-bfs-scenario-pack-v0-alpha.md`
- `target/debug/examples/compare_benchmark_reports artifacts/benchmark-reports/jump-point-search-scenario-pack-v0-alpha.json artifacts/benchmark-reports/rectangular-symmetry-reduction-scenario-pack-v0-alpha.json artifacts/benchmark-reports/jump-point-search-vs-rectangular-symmetry-reduction-scenario-pack-v0-alpha.md`

## Results

Captured JPS slopes on the frozen shared pack:

| Scenario | JPS slope (us) | Visited nodes |
| --- | ---: | ---: |
| `corpus-density-96` | `48.43` | `127` |
| `corpus-rooms-84x60` | `1059.19` | `4000` |
| `corpus-warehouse-96x64` | `72.35` | `144` |
| `corpus-gap-wall-128` | `119.63` | `254` |
| `stress-comb-80x48` | `20.47` | `60` |

Shared standing after the first wave:

- vs `Bfs`: `JumpPointSearch` faster on `4/5`
- vs `AStar`: `JumpPointSearch` faster on `4/5`
- vs `BidirectionalBfs`: `JumpPointSearch` faster on `4/5`
- vs `RectangularSymmetryReduction`: `JumpPointSearch` faster on `4/5`
- path-cost consistency remained `5/5` against every baseline

The remaining bad slice is `corpus-rooms-84x60`:

| Algorithm | Rooms slope (us) | Visited nodes |
| --- | ---: | ---: |
| `Bfs` | `123.96` | `4698` |
| `BidirectionalBfs` | `139.13` | `4687` |
| `RectangularSymmetryReduction` | `337.77` | `934` |
| `JumpPointSearch` | `1059.19` | `4000` |
| `AStar` | `1860.29` | `4000` |

## Observations

- The narrowed JPS packet adds real new signal: it now dominates density,
  warehouse, chokepoint, and comb against the current baseline portfolio.
- Rooms remains a severe weakness. JPS preserves exact path cost there, but its
  runtime is still much closer to the worst-case heuristic-search shape than to
  the frontier baselines.
- The first full-suite recapture left `bfs` without the expected Criterion
  directories, so the canonical BFS report had to be refreshed from an isolated
  `cargo bench --bench baseline 'bfs/'` rerun. The portfolio artifacts are now
  current, but the capture path is still slightly fragile under the all-suite
  wave.

## Decision

- Keep `JumpPointSearch` as a measured portfolio baseline.
- Mark `jump-point-search-cardinal-pruning-v0` implemented and validated.
- Do not claim a new default from `C025` alone; the next cycle should explain
  the rooms-heavy slowdown before any promotion decision.
