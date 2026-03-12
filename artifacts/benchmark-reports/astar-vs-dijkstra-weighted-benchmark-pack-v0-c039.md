# Benchmark Comparison

Pack: `weighted-benchmark-pack-v0-alpha`
Left: `astar`
Right: `dijkstra`
Command: `cargo bench --bench baseline`
Manifest: `fixtures/weighted_benchmark_scenario_pack_v0.toml`
Captured_at: `1773323639` vs `1773323639`

Summary:
- `astar` faster on `4` scenarios
- `dijkstra` faster on `2` scenarios
- path-result consistency confirmed on `6/6` scenarios

| Scenario | Family | Slice | astar slope (us) | dijkstra slope (us) | Delta dijkstra-astar (us) | astar/dijkstra speedup | Visited nodes (astar/dijkstra) | Path-cost consistency |
| --- | --- | --- | ---: | ---: | ---: | ---: | --- | --- |
| `weighted-detour-7x3` | `weighted-detour` | `corpus` | `0.85` | `0.79` | `-0.06` | `1.08x` | `16` / `17` | `ok` |
| `weighted-gap-wall-9x9` | `weighted-chokepoint` | `corpus` | `1.79` | `2.37` | `+0.58` | `0.76x` | `41` / `50` | `ok` |
| `weighted-terrain-bands-12x12` | `structured-terrain` | `corpus` | `6.43` | `5.95` | `-0.49` | `1.08x` | `144` / `144` | `ok` |
| `weighted-ridge-bands-24x24` | `weighted-ridge-bands` | `corpus` | `9.87` | `30.95` | `+21.07` | `0.32x` | `198` / `513` | `ok` |
| `weighted-warehouse-lanes-24x18` | `weighted-warehouse-lanes` | `corpus` | `15.61` | `16.23` | `+0.61` | `0.96x` | `334` / `360` | `ok` |
| `weighted-comb-trap-20x10` | `weighted-heuristic-traps` | `stress` | `6.14` | `6.35` | `+0.22` | `0.97x` | `144` / `152` | `ok` |
