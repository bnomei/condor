# C031 Rectangular Symmetry Reduction Materialization Keep

Captured for `pathfinding-algorithm-bakeoff/C031`.

## Hypothesis

If `RectangularSymmetryReduction` materializes its room-side structure once per
query instead of rediscovering perimeter connectivity during expansion, then it
should preserve exact path semantics while cutting the remaining implementation
overhead on most frozen-pack scenarios.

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

Compared with the prior canonical RSR report, the materialized path improved
`4/5` frozen-pack slices while preserving visited-node counts and path costs on
all five:

- density: `801.28 -> 264.37 us`
- rooms: `337.77 -> 182.72 us`
- warehouse: `894.28 -> 510.82 us`
- gap-wall: `316.33 -> 225.88 us`
- comb: `27.05 -> 37.69 us`

Portfolio standing after the refresh:

- faster than `Bfs` on `2/5` scenarios
- faster than `AStar` on `2/5` scenarios
- faster than `BidirectionalBfs` on `2/5` scenarios
- path-cost consistency preserved on `5/5` scenarios in all refreshed pairwise
  comparisons

The specialist win shape remains rooms plus comb. The materialized packet makes
that specialist baseline materially cheaper without changing the broader
portfolio leader.

## Decision

- Keep the materialized RSR implementation.
- Keep `RectangularSymmetryReduction` as a measured specialist baseline with a
  new canonical report.
- Close `rectangular-symmetry-reduction-materialization-v0`.
- Return the bakeoff to a post-RSR selection cycle for the next bounded packet.
