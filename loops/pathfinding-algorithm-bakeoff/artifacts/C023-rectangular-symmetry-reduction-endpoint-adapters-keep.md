# C023 Rectangular Symmetry Reduction Endpoint Adapters Keep

Captured for `pathfinding-algorithm-bakeoff/C023`.

## Hypothesis

If one of the remaining stable RSR costs is repeated inserted-endpoint adapter
recovery, then precomputing the start and goal connection adapters once per
query should improve the isolated RSR wave without reopening broader room
materialization work.

## Validation

- `cargo fmt --all`
- `cargo test`
- `cargo check --benches`
- `cargo clippy --all-targets --all-features -- -D warnings`
- `cargo bench --bench baseline 'rectangular-symmetry-reduction/'`
- `cargo bench --bench baseline`
- `cargo run --example capture_benchmark_report -- bfs artifacts/benchmark-reports/bfs-scenario-pack-v0-alpha.json`
- `cargo run --example capture_benchmark_report -- astar artifacts/benchmark-reports/astar-scenario-pack-v0-alpha.json`
- `cargo run --example capture_benchmark_report -- bidirectional-bfs artifacts/benchmark-reports/bidirectional-bfs-scenario-pack-v0-alpha.json`
- `cargo run --example capture_benchmark_report -- rectangular-symmetry-reduction artifacts/benchmark-reports/rectangular-symmetry-reduction-scenario-pack-v0-alpha.json`
- `cargo run --example compare_benchmark_reports -- artifacts/benchmark-reports/bfs-scenario-pack-v0-alpha.json artifacts/benchmark-reports/rectangular-symmetry-reduction-scenario-pack-v0-alpha.json artifacts/benchmark-reports/bfs-vs-rectangular-symmetry-reduction-scenario-pack-v0-alpha.md`
- `cargo run --example compare_benchmark_reports -- artifacts/benchmark-reports/astar-scenario-pack-v0-alpha.json artifacts/benchmark-reports/rectangular-symmetry-reduction-scenario-pack-v0-alpha.json artifacts/benchmark-reports/astar-vs-rectangular-symmetry-reduction-scenario-pack-v0-alpha.md`
- `cargo run --example compare_benchmark_reports -- artifacts/benchmark-reports/bidirectional-bfs-scenario-pack-v0-alpha.json artifacts/benchmark-reports/rectangular-symmetry-reduction-scenario-pack-v0-alpha.json artifacts/benchmark-reports/bidirectional-bfs-vs-rectangular-symmetry-reduction-scenario-pack-v0-alpha.md`

## Results

Isolated RSR wave against the restored pre-cycle baseline:

| Scenario | Restored pre-cycle RSR (us) | Endpoint-adapter candidate (us) | Delta (us) | Result |
| --- | ---: | ---: | ---: | --- |
| `corpus-density-96` | `267.46` | `267.94` | `+0.48` | `within-noise` |
| `corpus-rooms-84x60` | `213.06` | `204.57` | `-8.49` | `improved` |
| `corpus-warehouse-96x64` | `602.38` | `550.15` | `-52.23` | `improved` |
| `corpus-gap-wall-128` | `267.23` | `242.17` | `-25.06` | `improved` |
| `stress-comb-80x48` | `27.40` | `25.55` | `-1.85` | `improved` |

Shared full-wave standing after the keep:

- vs `Bfs`: `RectangularSymmetryReduction` faster on `2/5`
- vs `AStar`: `RectangularSymmetryReduction` faster on `1/5`
- vs `BidirectionalBfs`: `RectangularSymmetryReduction` faster on `3/5`
- path-cost consistency remained `5/5` against every baseline

Captured RSR slopes in the shared wave:

| Scenario | RSR slope (us) |
| --- | ---: |
| `corpus-density-96` | `483.56` |
| `corpus-rooms-84x60` | `275.24` |
| `corpus-warehouse-96x64` | `1109.02` |
| `corpus-gap-wall-128` | `248.05` |
| `stress-comb-80x48` | `25.77` |

## Observations

- The isolated wave is the real keep signal here: the adapter packet improved
  `4/5` slices and held the remaining one within noise without touching room
  macro-target generation.
- The shared four-algorithm wave was noisier on density and warehouse than the
  isolated run, but it still preserved the specialist portfolio shape:
  - `RectangularSymmetryReduction` still beats `AStar` on rooms
  - `RectangularSymmetryReduction` still beats `Bfs` on gap-wall and comb
  - `RectangularSymmetryReduction` now also beats `BidirectionalBfs` on density
- This is evidence that query-local inserted-endpoint reuse is a good keep even
  though broader touched-room materialization is still too expensive.

## Decision

- Keep the query-local inserted-endpoint adapter packet.
- Keep `RectangularSymmetryReduction` on the new `C023` baseline.
- Leave `rectangular-symmetry-reduction-materialization-v0` open only for any
  smaller remaining room-side reuse that can beat `C023`; do not retry broad
  touched-room materialization.
