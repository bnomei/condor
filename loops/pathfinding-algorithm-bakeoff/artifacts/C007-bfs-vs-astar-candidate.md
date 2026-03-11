# Benchmark Comparison

Pack: `scenario-pack-v0-alpha`
Left: `bfs`
Right: `astar`
Command: `cargo bench --bench baseline`
Manifest: `fixtures/benchmark_scenario_pack_v0.toml`
Captured_at: `1773241114` vs `1773241114`

Summary:
- `bfs` faster on `3` scenarios
- `astar` faster on `2` scenarios
- path-result consistency confirmed on `5/5` scenarios

| Scenario | Family | Slice | bfs slope (us) | astar slope (us) | Delta astar-bfs (us) | bfs/astar speedup | Visited nodes (bfs/astar) | Path-cost consistency |
| --- | --- | --- | ---: | ---: | ---: | ---: | --- | --- |
| `corpus-density-96` | `synthetic-density` | `corpus` | `312.16` | `138.07` | `-174.09` | `2.26x` | `6418` / `1653` | `ok` |
| `corpus-rooms-84x60` | `synthetic-rooms` | `corpus` | `135.10` | `195.40` | `+60.30` | `0.69x` | `4698` / `4520` | `ok` |
| `corpus-warehouse-96x64` | `structured-warehouse` | `corpus` | `154.31` | `305.93` | `+151.62` | `0.50x` | `5304` / `5304` | `ok` |
| `corpus-gap-wall-128` | `synthetic-chokepoint` | `corpus` | `432.03` | `766.86` | `+334.83` | `0.56x` | `16255` / `12161` | `ok` |
| `stress-comb-80x48` | `adversarial-comb` | `stress` | `55.69` | `5.87` | `-49.82` | `9.48x` | `2033` / `80` | `ok` |
