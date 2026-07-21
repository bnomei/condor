# Benchmark Comparison

Pack: `scenario-pack-v0-alpha`
Left: `bfs`
Right: `astar`
Command: `cargo bench --bench baseline`
Manifest: `fixtures/benchmark_scenario_pack_v0.toml`
Captured_at: `1773242963` vs `1773242963`

Summary:
- `bfs` faster on `1` scenarios
- `astar` faster on `4` scenarios
- path-result consistency confirmed on `5/5` scenarios

| Scenario | Family | Slice | bfs slope (us) | astar slope (us) | Delta astar-bfs (us) | bfs/astar speedup | Visited nodes (bfs/astar) | Path-cost consistency |
| --- | --- | --- | ---: | ---: | ---: | ---: | --- | --- |
| `corpus-density-96` | `synthetic-density` | `corpus` | `254.39` | `14.68` | `-239.70` | `17.33x` | `6418` / `191` | `ok` |
| `corpus-rooms-84x60` | `synthetic-rooms` | `corpus` | `132.73` | `356.39` | `+223.67` | `0.37x` | `4698` / `4000` | `ok` |
| `corpus-warehouse-96x64` | `structured-warehouse` | `corpus` | `149.35` | `14.11` | `-135.25` | `10.59x` | `5304` / `159` | `ok` |
| `corpus-gap-wall-128` | `synthetic-chokepoint` | `corpus` | `440.64` | `22.71` | `-417.92` | `19.40x` | `16255` / `255` | `ok` |
| `stress-comb-80x48` | `adversarial-comb` | `stress` | `60.60` | `6.23` | `-54.36` | `9.72x` | `2033` / `80` | `ok` |
