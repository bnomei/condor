# Benchmark Comparison

Pack: `weighted-benchmark-pack-v0-alpha`
Left: `astar`
Right: `dijkstra`
Command: `cargo bench --bench baseline`
Manifest: `fixtures/weighted_benchmark_scenario_pack_v0.toml`
Captured_at: `1773328914` vs `1773325202`

Summary:
- `astar` faster on `3` scenarios
- `dijkstra` faster on `3` scenarios
- path-result consistency confirmed on `6/6` scenarios

| Scenario | Family | Slice | astar slope (us) | dijkstra slope (us) | Delta dijkstra-astar (us) | astar/dijkstra speedup | Visited nodes (astar/dijkstra) | Path-cost consistency |
| --- | --- | --- | ---: | ---: | ---: | ---: | --- | --- |
| `weighted-detour-7x3` | `weighted-detour` | `corpus` | `0.62` | `0.78` | `+0.15` | `0.80x` | `9` / `17` | `ok` |
| `weighted-gap-wall-9x9` | `weighted-chokepoint` | `corpus` | `1.82` | `1.96` | `+0.14` | `0.93x` | `33` / `50` | `ok` |
| `weighted-terrain-bands-12x12` | `structured-terrain` | `corpus` | `5.97` | `5.47` | `-0.50` | `1.09x` | `100` / `144` | `ok` |
| `weighted-ridge-bands-24x24` | `weighted-ridge-bands` | `corpus` | `9.52` | `26.07` | `+16.55` | `0.37x` | `164` / `513` | `ok` |
| `weighted-warehouse-lanes-24x18` | `weighted-warehouse-lanes` | `corpus` | `19.05` | `15.14` | `-3.91` | `1.26x` | `301` / `360` | `ok` |
| `weighted-comb-trap-20x10` | `weighted-heuristic-traps` | `stress` | `7.72` | `5.82` | `-1.91` | `1.33x` | `143` / `152` | `ok` |
