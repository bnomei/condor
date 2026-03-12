# Benchmark Comparison

Pack: `weighted-benchmark-pack-v0-alpha`
Left: `astar`
Right: `dijkstra`
Command: `cargo bench --bench baseline`
Manifest: `fixtures/weighted_benchmark_scenario_pack_v0.toml`
Captured_at: `1773325041` vs `1773325202`

Summary:
- `astar` faster on `3` scenarios
- `dijkstra` faster on `3` scenarios
- path-result consistency confirmed on `6/6` scenarios

| Scenario | Family | Slice | astar slope (us) | dijkstra slope (us) | Delta dijkstra-astar (us) | astar/dijkstra speedup | Visited nodes (astar/dijkstra) | Path-cost consistency |
| --- | --- | --- | ---: | ---: | ---: | ---: | --- | --- |
| `weighted-detour-7x3` | `weighted-detour` | `corpus` | `0.80` | `0.78` | `-0.02` | `1.03x` | `16` / `17` | `ok` |
| `weighted-gap-wall-9x9` | `weighted-chokepoint` | `corpus` | `1.90` | `1.96` | `+0.06` | `0.97x` | `41` / `50` | `ok` |
| `weighted-terrain-bands-12x12` | `structured-terrain` | `corpus` | `6.23` | `5.47` | `-0.76` | `1.14x` | `144` / `144` | `ok` |
| `weighted-ridge-bands-24x24` | `weighted-ridge-bands` | `corpus` | `10.55` | `26.07` | `+15.52` | `0.40x` | `198` / `513` | `ok` |
| `weighted-warehouse-lanes-24x18` | `weighted-warehouse-lanes` | `corpus` | `15.76` | `15.14` | `-0.62` | `1.04x` | `334` / `360` | `ok` |
| `weighted-comb-trap-20x10` | `weighted-heuristic-traps` | `stress` | `5.77` | `5.82` | `+0.05` | `0.99x` | `144` / `152` | `ok` |
