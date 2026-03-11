# Benchmark Comparison

Pack: `scenario-pack-v0-alpha`
Left: `astar`
Right: `bidirectional-bfs`
Command: `cargo bench --bench baseline`
Manifest: `fixtures/benchmark_scenario_pack_v0.toml`
Captured_at: `1773242963` vs `1773242963`

Summary:
- `astar` faster on `4` scenarios
- `bidirectional-bfs` faster on `1` scenarios
- path-result consistency confirmed on `5/5` scenarios

| Scenario | Family | Slice | astar slope (us) | bidirectional-bfs slope (us) | Delta bidirectional-bfs-astar (us) | astar/bidirectional-bfs speedup | Visited nodes (astar/bidirectional-bfs) | Path-cost consistency |
| --- | --- | --- | ---: | ---: | ---: | ---: | --- | --- |
| `corpus-density-96` | `synthetic-density` | `corpus` | `14.68` | `227.37` | `+212.69` | `0.06x` | `191` / `5353` | `ok` |
| `corpus-rooms-84x60` | `synthetic-rooms` | `corpus` | `356.39` | `138.64` | `-217.75` | `2.57x` | `4000` / `4687` | `ok` |
| `corpus-warehouse-96x64` | `structured-warehouse` | `corpus` | `14.11` | `161.09` | `+146.98` | `0.09x` | `159` / `5251` | `ok` |
| `corpus-gap-wall-128` | `synthetic-chokepoint` | `corpus` | `22.71` | `355.21` | `+332.49` | `0.06x` | `255` / `12160` | `ok` |
| `stress-comb-80x48` | `adversarial-comb` | `stress` | `6.23` | `39.77` | `+33.54` | `0.16x` | `80` / `1220` | `ok` |
