# C016 Rectangular Symmetry Reduction Hot Path Keep

Captured for `pathfinding-algorithm-bakeoff/C016`.

## Hypothesis

If the kept RSR search shape is mostly paying for allocation-heavy helper
bookkeeping, then removing the remaining hot-path allocations and repeated
endpoint lookups should let runtime track the reduced graph better and produce
at least one kept corpus win.

## Validation

- `cargo fmt --all`
- `cargo test`
- `cargo check --benches`
- `cargo clippy --all-targets --all-features -- -D warnings`
- `cargo bench --bench baseline 'rectangular-symmetry-reduction/'`
- `cargo run --example capture_benchmark_report -- rectangular-symmetry-reduction artifacts/benchmark-reports/rectangular-symmetry-reduction-scenario-pack-v0-alpha.json`
- `cargo run --example compare_benchmark_reports -- artifacts/benchmark-reports/bfs-scenario-pack-v0-alpha.json artifacts/benchmark-reports/rectangular-symmetry-reduction-scenario-pack-v0-alpha.json artifacts/benchmark-reports/bfs-vs-rectangular-symmetry-reduction-scenario-pack-v0-alpha.md`
- `cargo run --example compare_benchmark_reports -- artifacts/benchmark-reports/astar-scenario-pack-v0-alpha.json artifacts/benchmark-reports/rectangular-symmetry-reduction-scenario-pack-v0-alpha.json artifacts/benchmark-reports/astar-vs-rectangular-symmetry-reduction-scenario-pack-v0-alpha.md`
- `cargo run --example compare_benchmark_reports -- artifacts/benchmark-reports/bidirectional-bfs-scenario-pack-v0-alpha.json artifacts/benchmark-reports/rectangular-symmetry-reduction-scenario-pack-v0-alpha.json artifacts/benchmark-reports/bidirectional-bfs-vs-rectangular-symmetry-reduction-scenario-pack-v0-alpha.md`

## Results

| Scenario | BFS (us) | A* (us) | Bidirectional BFS (us) | RSR (us) | Fastest |
| --- | ---: | ---: | ---: | ---: | --- |
| `corpus-density-96` | `264.94` | `14.27` | `223.36` | `288.42` | `A*` |
| `corpus-rooms-84x60` | `128.86` | `335.21` | `138.63` | `224.95` | `RectangularSymmetryReduction` |
| `corpus-warehouse-96x64` | `142.84` | `12.90` | `155.42` | `605.17` | `A*` |
| `corpus-gap-wall-128` | `489.79` | `22.68` | `335.17` | `261.77` | `A*` |
| `stress-comb-80x48` | `56.02` | `6.14` | `40.26` | `27.12` | `A*` |

## Observations

- Correctness stayed intact: the refreshed pairwise reports still confirm
  matching path results on `5/5` scenarios against `Bfs`, `AStar`, and
  `BidirectionalBfs`.
- The hot-path work materially changed the algorithm's standing:
  - rooms: `6578.91 us` -> `224.95 us`
  - warehouse: `15776.86 us` -> `605.17 us`
  - gap-wall: `11905.79 us` -> `261.77 us`
  - density: `519.77 us` -> `288.42 us`
  - comb: `38.23 us` -> `27.12 us`
- `RectangularSymmetryReduction` is now the fastest algorithm on the frozen
  rooms slice, which means the reduced search shape can win inside the current
  portfolio once helper churn is cut down.
- It also now beats both `Bfs` and `BidirectionalBfs` on the chokepoint and
  comb slices while preserving the large visited-node reductions from `C015`.
- `AStar` remains the best general default on `4/5` scenarios, and warehouse is
  still the clearest remaining RSR loss.
- The remaining overhead now looks narrower than in `C015`: per-query room
  decomposition and repeated macro-edge materialization are the most plausible
  next targets.

## Decision

- Keep the hot-path refactor.
- Reclassify `RectangularSymmetryReduction` from "measured but overhead-bound"
  to a kept specialist baseline that wins the current rooms slice.
- Keep `AStar` as the default overall algorithm on the frozen pack.
- Aim the next bounded packet at selective room-structure reuse instead of
  reintroducing broad eager materialization.
