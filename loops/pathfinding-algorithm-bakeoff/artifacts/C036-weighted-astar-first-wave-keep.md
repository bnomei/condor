# C036 Weighted AStar First Wave Keep

Captured for `pathfinding-algorithm-bakeoff/C036`.

## Hypothesis

If weighted `AStar` lands end-to-end on the frozen weighted pack, it should
become the first informed weighted competitor and beat the canonical weighted
`Dijkstra` baseline on most or all weighted scenarios without path-cost
regressions.

## Validation

- `cargo test`
- `cargo check --benches`
- `cargo bench --bench baseline`
- `cargo run --example capture_benchmark_report -- weighted dijkstra`
- `cargo run --example capture_benchmark_report -- weighted astar`
- `cargo run --example compare_benchmark_reports -- artifacts/benchmark-reports/astar-weighted-benchmark-pack-v0-alpha.json artifacts/benchmark-reports/dijkstra-weighted-benchmark-pack-v0-alpha.json artifacts/benchmark-reports/astar-vs-dijkstra-weighted-benchmark-pack-v0-alpha.md`
- `cargo fmt --all`
- `cargo clippy --all-targets --all-features -- -D warnings`

## Results

Captured weighted `AStar` slopes on the frozen weighted pack:

| Scenario | `AStar` slope (us) | `Dijkstra` slope (us) | `AStar` visited nodes | `Dijkstra` visited nodes | Path cost |
| --- | ---: | ---: | ---: | ---: | ---: |
| `weighted-detour-7x3` | `0.55` | `1.13` | `9` | `17` | `8` |
| `weighted-gap-wall-9x9` | `1.67` | `3.62` | `33` | `50` | `16` |
| `weighted-terrain-bands-12x12` | `4.99` | `11.39` | `100` | `144` | `41` |

Shared standing after the first weighted wave:

- `AStar` faster on `3/3`
- `Dijkstra` faster on `0/3`
- path-cost consistency remained `3/3`

## Observations

- Weighted `AStar` now provides a real informed baseline for weighted terrain
  instead of leaving weighted work trapped at uninformed expansion.
- The current weighted evaluator is still narrow: the frozen pack has only
  three small scenarios, so the next leverage question is more about evaluator
  breadth than algorithm existence.
- The weighted benchmark lane is now structurally healthy: both weighted
  algorithms can be measured, captured, and compared under the same manifest
  and report schema.

## Decision

- Keep `weighted-astar-v0`.
- Mark `weighted-astar-v0` implemented and validated.
- Treat weighted `AStar` as the current weighted portfolio leader on the
  frozen weighted pack.
- Point the next cycle at post-weighted-`AStar` selection, with weighted
  evaluator expansion as the leading candidate branch over another immediate
  weighted algorithm packet.
