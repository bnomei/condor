# Benchmark Comparison

Pack: `scenario-pack-v0-alpha`
Left: `jump-point-search`
Right: `astar`
Command: `cargo bench --bench baseline`
Manifest: `fixtures/benchmark_scenario_pack_v0.toml`
Captured_at: `1773254103` vs `1773254218`

Summary:
- `jump-point-search` faster on `4` scenarios
- `astar` faster on `1` scenarios
- path-result consistency confirmed on `5/5` scenarios

| Scenario | Family | Slice | jump-point-search slope (us) | astar slope (us) | Delta astar-jump-point-search (us) | jump-point-search/astar speedup | Visited nodes (jump-point-search/astar) | Path-cost consistency |
| --- | --- | --- | ---: | ---: | ---: | ---: | --- | --- |
| `corpus-density-96` | `synthetic-density` | `corpus` | `48.43` | `53.84` | `+5.42` | `0.90x` | `127` / `191` | `ok` |
| `corpus-rooms-84x60` | `synthetic-rooms` | `corpus` | `1059.19` | `1860.29` | `+801.10` | `0.57x` | `4000` / `4000` | `ok` |
| `corpus-warehouse-96x64` | `structured-warehouse` | `corpus` | `72.35` | `57.69` | `-14.66` | `1.25x` | `144` / `159` | `ok` |
| `corpus-gap-wall-128` | `synthetic-chokepoint` | `corpus` | `119.63` | `128.54` | `+8.91` | `0.93x` | `254` / `255` | `ok` |
| `stress-comb-80x48` | `adversarial-comb` | `stress` | `20.47` | `38.82` | `+18.35` | `0.53x` | `60` / `80` | `ok` |
