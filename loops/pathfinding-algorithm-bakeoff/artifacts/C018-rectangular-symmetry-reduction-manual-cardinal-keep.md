# C018 Rectangular Symmetry Reduction Manual Cardinal Keep

Captured for `pathfinding-algorithm-bakeoff/C018`.

## Hypothesis

If part of the remaining `RectangularSymmetryReduction` overhead still comes
from generic per-expansion neighbor allocation rather than room geometry, then
switching the search loop to direct cardinal-neighbor checks and adding focused
inserted-endpoint regression coverage should improve or hold the kept `C016`
competitive shape without retrying a broader materialization packet.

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
| `corpus-density-96` | `243.22` | `13.83` | `239.20` | `323.58` | `A*` |
| `corpus-rooms-84x60` | `149.53` | `375.55` | `144.10` | `214.19` | `BidirectionalBfs` |
| `corpus-warehouse-96x64` | `147.22` | `13.92` | `158.01` | `577.80` | `A*` |
| `corpus-gap-wall-128` | `466.84` | `25.28` | `366.00` | `263.42` | `A*` |
| `stress-comb-80x48` | `54.17` | `6.31` | `46.25` | `27.66` | `A*` |

Pairwise standing in the captured wave:

- vs `Bfs`: `RectangularSymmetryReduction` faster on `2/5`
- vs `BidirectionalBfs`: `RectangularSymmetryReduction` faster on `2/5`
- vs `AStar`: `RectangularSymmetryReduction` faster on `1/5`
- path-cost consistency remained `5/5` against every baseline

Reference deltas against the kept `C016` isolated RSR baseline:

- density: `288.42 -> 323.58 us`
- rooms: `224.95 -> 214.19 us`
- warehouse: `605.17 -> 577.80 us`
- gap-wall: `261.77 -> 263.42 us`
- comb: `27.12 -> 27.66 us`

## Observations

- The manual cardinal-successor path is a valid keep. It preserves the current
  RSR search shape and pairwise wins while removing one more allocation-heavy
  hot path from the search loop.
- The added focused regression now covers the inserted-endpoint doorway case
  directly inside the algorithm test module.
- Relative to the current captured wave, RSR still:
  - beats `AStar` on the rooms slice
  - beats `Bfs` and `BidirectionalBfs` on chokepoint and comb
  - preserves exact path-cost consistency on `5/5` scenarios
- This cycle did not close `rectangular-symmetry-reduction-materialization-v0`.
  It improved the kept baseline, but the next bounded packet is still lazy or
  room-local reuse that avoids eager whole-graph precompute.

## Decision

- Keep the manual cardinal-successor change and the focused inserted-endpoint
  regression test.
- Keep `rectangular-symmetry-reduction-materialization-v0` open as the next
  bounded packet.
- Do not retry eager full-graph materialization.
