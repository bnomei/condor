# Benchmark Comparison

Pack: `scenario-pack-v0-alpha`
Left: `astar`
Right: `rectangular-symmetry-reduction`
Command: `cargo bench --bench baseline`
Manifest: `fixtures/benchmark_scenario_pack_v0.toml`
Captured_at: `1773252078` vs `1773252078`

Summary:
- `astar` faster on `4` scenarios
- `rectangular-symmetry-reduction` faster on `1` scenarios
- path-result consistency confirmed on `5/5` scenarios

| Scenario | Family | Slice | astar slope (us) | rectangular-symmetry-reduction slope (us) | Delta rectangular-symmetry-reduction-astar (us) | astar/rectangular-symmetry-reduction speedup | Visited nodes (astar/rectangular-symmetry-reduction) | Path-cost consistency |
| --- | --- | --- | ---: | ---: | ---: | ---: | --- | --- |
| `corpus-density-96` | `synthetic-density` | `corpus` | `14.12` | `483.56` | `+469.44` | `0.03x` | `191` / `1648` | `ok` |
| `corpus-rooms-84x60` | `synthetic-rooms` | `corpus` | `338.45` | `275.24` | `-63.20` | `1.23x` | `4000` / `934` | `ok` |
| `corpus-warehouse-96x64` | `structured-warehouse` | `corpus` | `12.39` | `1109.02` | `+1096.63` | `0.01x` | `159` / `2311` | `ok` |
| `corpus-gap-wall-128` | `synthetic-chokepoint` | `corpus` | `52.96` | `248.05` | `+195.09` | `0.21x` | `255` / `569` | `ok` |
| `stress-comb-80x48` | `adversarial-comb` | `stress` | `6.17` | `25.77` | `+19.59` | `0.24x` | `80` / `80` | `ok` |
