# Benchmark Comparison

Pack: `weighted-benchmark-pack-v0-alpha`
Left: `astar`
Right: `dijkstra`
Command: `cargo bench --bench baseline`
Manifest: `fixtures/weighted_benchmark_scenario_pack_v0.toml`
Captured_at: `1773329191` vs `1773325202`

Summary:
- `astar` faster on `4` scenarios
- `dijkstra` faster on `2` scenarios
- path-result consistency confirmed on `6/6` scenarios

| Scenario | Family | Slice | astar slope (us) | dijkstra slope (us) | Delta dijkstra-astar (us) | astar/dijkstra speedup | Visited nodes (astar/dijkstra) | Path-cost consistency |
| --- | --- | --- | ---: | ---: | ---: | ---: | --- | --- |
| `weighted-detour-7x3` | `weighted-detour` | `corpus` | `0.54` | `0.78` | `+0.24` | `0.70x` | `9` / `17` | `ok` |
| `weighted-gap-wall-9x9` | `weighted-chokepoint` | `corpus` | `1.56` | `1.96` | `+0.41` | `0.79x` | `33` / `50` | `ok` |
| `weighted-terrain-bands-12x12` | `structured-terrain` | `corpus` | `4.98` | `5.47` | `+0.49` | `0.91x` | `100` / `144` | `ok` |
| `weighted-ridge-bands-24x24` | `weighted-ridge-bands` | `corpus` | `8.23` | `26.07` | `+17.84` | `0.32x` | `164` / `513` | `ok` |
| `weighted-warehouse-lanes-24x18` | `weighted-warehouse-lanes` | `corpus` | `16.20` | `15.14` | `-1.06` | `1.07x` | `301` / `360` | `ok` |
| `weighted-comb-trap-20x10` | `weighted-heuristic-traps` | `stress` | `7.04` | `5.82` | `-1.22` | `1.21x` | `143` / `152` | `ok` |
