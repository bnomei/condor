# Benchmark Comparison

Pack: `scenario-pack-v0-alpha`
Left: `astar`
Right: `rectangular-symmetry-reduction`
Command: `cargo bench --bench baseline`
Manifest: `fixtures/benchmark_scenario_pack_v0.toml`
Captured_at: `1773254218` vs `1773258491`

Summary:
- `astar` faster on `3` scenarios
- `rectangular-symmetry-reduction` faster on `2` scenarios
- path-result consistency confirmed on `5/5` scenarios

| Scenario | Family | Slice | astar slope (us) | rectangular-symmetry-reduction slope (us) | Delta rectangular-symmetry-reduction-astar (us) | astar/rectangular-symmetry-reduction speedup | Visited nodes (astar/rectangular-symmetry-reduction) | Path-cost consistency |
| --- | --- | --- | ---: | ---: | ---: | ---: | --- | --- |
| `corpus-density-96` | `synthetic-density` | `corpus` | `53.84` | `264.37` | `+210.53` | `0.20x` | `191` / `1648` | `ok` |
| `corpus-rooms-84x60` | `synthetic-rooms` | `corpus` | `1860.29` | `182.72` | `-1677.58` | `10.18x` | `4000` / `934` | `ok` |
| `corpus-warehouse-96x64` | `structured-warehouse` | `corpus` | `57.69` | `510.82` | `+453.13` | `0.11x` | `159` / `2311` | `ok` |
| `corpus-gap-wall-128` | `synthetic-chokepoint` | `corpus` | `128.54` | `225.88` | `+97.35` | `0.57x` | `255` / `569` | `ok` |
| `stress-comb-80x48` | `adversarial-comb` | `stress` | `38.82` | `37.69` | `-1.13` | `1.03x` | `80` / `80` | `ok` |
