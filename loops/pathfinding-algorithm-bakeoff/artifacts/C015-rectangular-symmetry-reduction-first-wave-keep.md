# C015 Rectangular Symmetry Reduction First Wave Keep

Captured for `pathfinding-algorithm-bakeoff/C015`.

## Hypothesis

If 4-connected symmetry reduction is the right next family for the current
rooms-heavy 4-way contract, then the first implementation should preserve
correctness while showing materially better runtime on the rooms slice or other
structure-heavy slices in the frozen `v0` scenario pack.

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

| Scenario | BFS (us) | A* (us) | Bidirectional BFS (us) | RSR (us) | Fastest |
| --- | ---: | ---: | ---: | ---: | --- |
| `corpus-density-96` | `281.37` | `14.06` | `418.98` | `519.77` | `A*` |
| `corpus-rooms-84x60` | `131.73` | `328.83` | `289.00` | `6578.91` | `Bfs` |
| `corpus-warehouse-96x64` | `141.22` | `12.13` | `194.00` | `15776.86` | `A*` |
| `corpus-gap-wall-128` | `468.78` | `42.27` | `353.55` | `11905.79` | `A*` |
| `stress-comb-80x48` | `52.30` | `11.31` | `49.35` | `38.23` | `A*` |

## Observations

- Correctness stayed intact across the whole pack: the pairwise reports confirm
  matching path results on `5/5` scenarios against every baseline.
- The implementation does reduce search breadth sharply on several slices:
  - rooms: `934` visited nodes vs `4698` for `Bfs` and `4000` for `A*`
  - gap-wall: `569` vs `16255` for `Bfs`
  - comb: `80` visited nodes, matching `A*`
- Runtime does not track that search reduction yet. The current implementation
  loses badly on every corpus scenario and only beats `Bfs` and
  `BidirectionalBfs` on the stress comb case.
- The gap between visited nodes and runtime points at implementation overhead,
  not search-shape failure:
  - per-query room decomposition
  - on-the-fly macro-edge generation
  - repeated segment allocation and reconstruction work
- This wave also flushed out and fixed a real harness issue: benchmark report
  capture now tolerates `null` Criterion slope estimates by falling back to the
  median statistic.

## Decision

- Keep `RectangularSymmetryReduction` as a measured portfolio baseline and keep
  the benchmark-capture hardening.
- Do not treat this implementation as a new default or a performance keep.
- Aim the next cycle at reducing RSR overhead before trying another algorithm
  family.
