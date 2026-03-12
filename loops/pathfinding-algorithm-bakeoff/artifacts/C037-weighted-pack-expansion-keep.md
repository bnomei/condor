# C037 Weighted Pack Expansion Keep

Captured for `pathfinding-algorithm-bakeoff/C037`.

## Hypothesis

If the weighted evaluator widens beyond the original three small scenarios,
then the weighted portfolio should reveal whether `AStar` still leads the lane
under broader terrain-like, structured, and adversarial weighted cases, or
whether the original `3/3` sweep was too narrow to trust.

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

Expanded weighted standing on the widened pack:

| Scenario | `AStar` slope (us) | `Dijkstra` slope (us) | `AStar` visited nodes | `Dijkstra` visited nodes | Path cost |
| --- | ---: | ---: | ---: | ---: | ---: |
| `weighted-detour-7x3` | `0.55` | `0.78` | `9` | `17` | `8` |
| `weighted-gap-wall-9x9` | `1.61` | `2.05` | `33` | `50` | `16` |
| `weighted-terrain-bands-12x12` | `5.18` | `5.70` | `100` | `144` | `41` |
| `weighted-ridge-bands-24x24` | `8.60` | `26.78` | `164` | `513` | `39` |
| `weighted-warehouse-lanes-24x18` | `16.46` | `15.44` | `301` | `360` | `43` |
| `weighted-comb-trap-20x10` | `6.74` | `6.01` | `143` | `152` | `37` |

Shared standing after the wider weighted wave:

- `AStar` faster on `4/6`
- `Dijkstra` faster on `2/6`
- path-cost consistency remained `6/6`

## Observations

- The wider weighted evaluator keeps `AStar` as the weighted portfolio leader,
  but it removes the earlier illusion of universal dominance.
- `AStar` is strongest on the terrain-like weighted cases and still improves
  visited-node counts on every weighted scenario.
- `Dijkstra` now owns two small weighted slices:
  `weighted-warehouse-lanes-24x18` and `weighted-comb-trap-20x10`.
  Those are the right next diagnostic targets for weighted search-shape work.

## Decision

- Keep `weighted-benchmark-pack-expansion-v0`.
- Refresh the weighted baseline on the widened pack.
- Keep weighted `AStar` as the current weighted portfolio leader, but do not
  treat it as universally dominant anymore.
- Point the next cycle at weighted diagnostics on
  `weighted-warehouse-lanes-24x18` and `weighted-comb-trap-20x10` before
  adding another weighted algorithm family.
