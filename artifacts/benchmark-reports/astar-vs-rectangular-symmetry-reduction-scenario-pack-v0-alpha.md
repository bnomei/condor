# Benchmark Comparison

Pack: `scenario-pack-v0-alpha`
Left: `astar`
Right: `rectangular-symmetry-reduction`
Command: `cargo bench --bench baseline`
Manifest: `fixtures/benchmark_scenario_pack_v0.toml`
Captured_at: `1773247339` vs `1773247443`

Summary:
- `astar` faster on `4` scenarios
- `rectangular-symmetry-reduction` faster on `1` scenarios
- path-result consistency confirmed on `5/5` scenarios

| Scenario | Family | Slice | astar slope (us) | rectangular-symmetry-reduction slope (us) | Delta rectangular-symmetry-reduction-astar (us) | astar/rectangular-symmetry-reduction speedup | Visited nodes (astar/rectangular-symmetry-reduction) | Path-cost consistency |
| --- | --- | --- | ---: | ---: | ---: | ---: | --- | --- |
| `corpus-density-96` | `synthetic-density` | `corpus` | `14.27` | `288.42` | `+274.14` | `0.05x` | `191` / `1648` | `ok` |
| `corpus-rooms-84x60` | `synthetic-rooms` | `corpus` | `335.21` | `224.95` | `-110.26` | `1.49x` | `4000` / `934` | `ok` |
| `corpus-warehouse-96x64` | `structured-warehouse` | `corpus` | `12.90` | `605.17` | `+592.27` | `0.02x` | `159` / `2311` | `ok` |
| `corpus-gap-wall-128` | `synthetic-chokepoint` | `corpus` | `22.68` | `261.77` | `+239.09` | `0.09x` | `255` / `569` | `ok` |
| `stress-comb-80x48` | `adversarial-comb` | `stress` | `6.14` | `27.12` | `+20.98` | `0.23x` | `80` / `80` | `ok` |
