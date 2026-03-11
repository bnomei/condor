# Benchmark Comparison

Pack: `scenario-pack-v0-alpha`
Left: `bfs`
Right: `astar`
Command: `cargo bench --bench baseline`
Manifest: `fixtures/benchmark_scenario_pack_v0.toml`
Captured_at: `1773241935` vs `1773241935`

Summary:
- `bfs` faster on `1` scenarios
- `astar` faster on `4` scenarios
- path-result consistency confirmed on `5/5` scenarios

| Scenario | Family | Slice | bfs slope (us) | astar slope (us) | Delta astar-bfs (us) | bfs/astar speedup | Visited nodes (bfs/astar) | Path-cost consistency |
| --- | --- | --- | ---: | ---: | ---: | ---: | --- | --- |
| `corpus-density-96` | `synthetic-density` | `corpus` | `945.59` | `25.48` | `-920.11` | `37.11x` | `6418` / `191` | `ok` |
| `corpus-rooms-84x60` | `synthetic-rooms` | `corpus` | `222.36` | `346.75` | `+124.39` | `0.64x` | `4698` / `4000` | `ok` |
| `corpus-warehouse-96x64` | `structured-warehouse` | `corpus` | `180.53` | `19.65` | `-160.88` | `9.19x` | `5304` / `159` | `ok` |
| `corpus-gap-wall-128` | `synthetic-chokepoint` | `corpus` | `564.72` | `36.75` | `-527.96` | `15.37x` | `16255` / `255` | `ok` |
| `stress-comb-80x48` | `adversarial-comb` | `stress` | `58.51` | `9.63` | `-48.87` | `6.07x` | `2033` / `80` | `ok` |
