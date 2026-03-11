# C016 Rectangular Symmetry Reduction Hot Path Keep

Captured for `pathfinding-algorithm-bakeoff/C016`.

## Hypothesis

If the current `RectangularSymmetryReduction` runtime is dominated more by
allocation-heavy edge bookkeeping than by the reduced search shape itself, then
replacing stored path segments with parent-only reconstruction and reducing
per-expansion target materialization should cut runtime materially without
changing correctness or the visited-node profile.

## Validation

- `cargo fmt --all`
- `cargo test`
- `cargo check --benches`
- `cargo clippy --all-targets --all-features -- -D warnings`
- `cargo bench --bench baseline`
- `cargo run --example capture_benchmark_report -- bfs artifacts/benchmark-reports/bfs-scenario-pack-v0-alpha.json`
- `cargo run --example capture_benchmark_report -- astar artifacts/benchmark-reports/astar-scenario-pack-v0-alpha.json`
- `cargo run --example capture_benchmark_report -- bidirectional-bfs artifacts/benchmark-reports/bidirectional-bfs-scenario-pack-v0-alpha.json`
- `cargo run --example capture_benchmark_report -- rectangular-symmetry-reduction artifacts/benchmark-reports/rectangular-symmetry-reduction-scenario-pack-v0-alpha.json`
- `cargo run --example compare_benchmark_reports -- artifacts/benchmark-reports/bfs-scenario-pack-v0-alpha.json artifacts/benchmark-reports/rectangular-symmetry-reduction-scenario-pack-v0-alpha.json artifacts/benchmark-reports/bfs-vs-rectangular-symmetry-reduction-scenario-pack-v0-alpha.md`
- `cargo run --example compare_benchmark_reports -- artifacts/benchmark-reports/astar-scenario-pack-v0-alpha.json artifacts/benchmark-reports/rectangular-symmetry-reduction-scenario-pack-v0-alpha.json artifacts/benchmark-reports/astar-vs-rectangular-symmetry-reduction-scenario-pack-v0-alpha.md`
- `cargo run --example compare_benchmark_reports -- artifacts/benchmark-reports/bidirectional-bfs-scenario-pack-v0-alpha.json artifacts/benchmark-reports/rectangular-symmetry-reduction-scenario-pack-v0-alpha.json artifacts/benchmark-reports/bidirectional-bfs-vs-rectangular-symmetry-reduction-scenario-pack-v0-alpha.md`

## Results

| Scenario | RSR before (us) | RSR after (us) | Delta (us) | Improvement |
| --- | ---: | ---: | ---: | ---: |
| `corpus-density-96` | `519.77` | `330.52` | `-189.25` | `-36.41%` |
| `corpus-rooms-84x60` | `6578.91` | `2036.66` | `-4542.25` | `-69.04%` |
| `corpus-warehouse-96x64` | `15776.86` | `5654.07` | `-10122.79` | `-64.16%` |
| `corpus-gap-wall-128` | `11905.79` | `4021.40` | `-7884.39` | `-66.22%` |
| `stress-comb-80x48` | `38.23` | `29.33` | `-8.90` | `-23.28%` |

## Observations

- Correctness stayed intact: the refreshed pairwise reports still confirm
  matching path results on `5/5` scenarios against `Bfs`, `AStar`, and
  `BidirectionalBfs`.
- The refactor is a real keep. Runtime improved on all five scenarios, with the
  largest cuts on the room-heavy and structure-heavy slices that originally
  exposed the worst overhead.
- The portfolio ranking did not change:
  - `Bfs` is still faster than RSR on `4/5` scenarios.
  - `AStar` is still faster than RSR on `5/5` scenarios.
  - `BidirectionalBfs` is still faster than RSR on `4/5` scenarios.
- The visited-node profile is effectively unchanged from `C015`, which confirms
  the win came from cheaper bookkeeping rather than a different search shape.
- The remaining runtime loss is still dominated by repeated structure work:
  - per-query room decomposition
  - repeated perimeter/macro-target enumeration inside large rooms
  - repeated geometry recovery during reconstruction

## Decision

- Keep the hot-path refactor.
- Keep `RectangularSymmetryReduction` as a measured portfolio baseline, not a
  default.
- Aim the next bounded packet at materializing the reduced room graph or room
  decomposition more directly instead of continuing ad hoc micro-tuning in the
  current per-query implementation.
