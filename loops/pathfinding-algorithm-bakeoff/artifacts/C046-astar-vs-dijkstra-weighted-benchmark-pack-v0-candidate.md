# Benchmark Comparison

Pack: `weighted-benchmark-pack-v0-alpha`
Left: `astar`
Right: `dijkstra`
Command: `cargo bench --bench baseline`
Manifest: `fixtures/weighted_benchmark_scenario_pack_v0.toml`
Captured_at: `1773331342` vs `1773325202`

Summary:
- `astar` faster on `4` scenarios
- `dijkstra` faster on `2` scenarios
- path-result consistency confirmed on `6/6` scenarios

| Scenario | Family | Slice | astar slope (us) | dijkstra slope (us) | Delta dijkstra-astar (us) | astar/dijkstra speedup | Visited nodes (astar/dijkstra) | Path-cost consistency |
| --- | --- | --- | ---: | ---: | ---: | ---: | --- | --- |
| `weighted-detour-7x3` | `weighted-detour` | `corpus` | `0.56` | `0.78` | `+0.22` | `0.72x` | `8` / `17` | `ok` |
| `weighted-gap-wall-9x9` | `weighted-chokepoint` | `corpus` | `1.61` | `1.96` | `+0.35` | `0.82x` | `32` / `50` | `ok` |
| `weighted-terrain-bands-12x12` | `structured-terrain` | `corpus` | `5.42` | `5.47` | `+0.05` | `0.99x` | `99` / `144` | `ok` |
| `weighted-ridge-bands-24x24` | `weighted-ridge-bands` | `corpus` | `11.75` | `26.07` | `+14.32` | `0.45x` | `163` / `513` | `ok` |
| `weighted-warehouse-lanes-24x18` | `weighted-warehouse-lanes` | `corpus` | `17.13` | `15.14` | `-1.99` | `1.13x` | `300` / `360` | `ok` |
| `weighted-comb-trap-20x10` | `weighted-heuristic-traps` | `stress` | `7.37` | `5.82` | `-1.55` | `1.27x` | `142` / `152` | `ok` |
