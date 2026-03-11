# C002 BFS Baseline Capture

Captured for `pathfinding-algorithm-bakeoff/C002`.

## Run metadata

- Captured at: `2026-03-11T14:14:58Z`
- Command: `cargo bench --bench baseline`
- Algorithm: `bfs`
- Pack id: `scenario-pack-v0-alpha`
- Scenario manifest: `fixtures/benchmark_scenario_pack_v0.toml`
- Timing source: Criterion `slope.point_estimate` and confidence interval from `target/criterion/*/new/estimates.json`

## Results

| Benchmark id | Scenario id | Family | Slice | Dimensions | Slope (us) | 95% CI (us) | Median (us) |
| --- | --- | --- | --- | --- | ---: | --- | ---: |
| `bfs/corpus/synthetic-density/corpus-density-96` | `corpus-density-96` | `synthetic-density` | `corpus` | `96x96` | `244.34` | `242.60` to `246.04` | `241.59` |
| `bfs/corpus/synthetic-rooms/corpus-rooms-84x60` | `corpus-rooms-84x60` | `synthetic-rooms` | `corpus` | `84x60` | `128.11` | `127.55` to `128.73` | `128.23` |
| `bfs/corpus/structured-warehouse/corpus-warehouse-96x64` | `corpus-warehouse-96x64` | `structured-warehouse` | `corpus` | `96x64` | `148.76` | `147.56` to `150.09` | `148.17` |
| `bfs/corpus/synthetic-chokepoint/corpus-gap-wall-128` | `corpus-gap-wall-128` | `synthetic-chokepoint` | `corpus` | `128x128` | `474.50` | `471.26` to `477.98` | `470.84` |
| `bfs/stress/adversarial-comb/stress-comb-80x48` | `stress-comb-80x48` | `adversarial-comb` | `stress` | `80x48` | `52.46` | `52.24` to `52.74` | `52.22` |

## Observations

- The first manifest-backed comparison wave now exists and is suitable as the baseline for later algorithm cycles.
- `corpus-gap-wall-128` is the slowest scenario in the frozen `v0` pack and should remain in the comparison set because it exposes chokepoint-heavy traversal cost.
- `stress-comb-80x48` is much faster than the corpus cases, so it is useful as a degenerate-shape stress check but not as the primary promotion signal by itself.
- Search metrics such as `path_cost` and `visited_nodes` are available inside the benchmark harness but are not yet serialized into a stable artifact. That gap justifies `benchmark-report-schema-v0`.

## Exclusions

- The older bootstrap Criterion artifact `target/criterion/bfs_128x128-gap-wall/...` is not part of this wave because it predates the manifest-backed `v0` scenario pack.
