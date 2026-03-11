# Benchmark Comparison

Pack: `scenario-pack-v0-alpha`
Left: `astar`
Right: `astar`
Command: `cargo bench --bench baseline`
Manifest: `fixtures/benchmark_scenario_pack_v0.toml`
Captured_at: `1773240844` vs `1773241809`

Summary:
- `astar` faster on `4` scenarios
- `astar` faster on `1` scenarios
- path-result consistency confirmed on `5/5` scenarios

| Scenario | Family | Slice | astar slope (us) | astar slope (us) | Delta astar-astar (us) | astar/astar speedup | Visited nodes (astar/astar) | Path-cost consistency |
| --- | --- | --- | ---: | ---: | ---: | ---: | --- | --- |
| `corpus-density-96` | `synthetic-density` | `corpus` | `14.24` | `25.48` | `+11.24` | `0.56x` | `191` / `191` | `ok` |
| `corpus-rooms-84x60` | `synthetic-rooms` | `corpus` | `356.69` | `346.75` | `-9.94` | `1.03x` | `4000` / `4000` | `ok` |
| `corpus-warehouse-96x64` | `structured-warehouse` | `corpus` | `13.16` | `19.65` | `+6.49` | `0.67x` | `159` / `159` | `ok` |
| `corpus-gap-wall-128` | `synthetic-chokepoint` | `corpus` | `25.63` | `36.75` | `+11.12` | `0.70x` | `255` / `255` | `ok` |
| `stress-comb-80x48` | `adversarial-comb` | `stress` | `6.23` | `9.63` | `+3.40` | `0.65x` | `80` / `80` | `ok` |
