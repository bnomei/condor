# Benchmark Comparison

Pack: `scenario-pack-v0-alpha`
Left: `bfs`
Right: `rectangular-symmetry-reduction`
Command: `cargo bench --bench baseline`
Manifest: `fixtures/benchmark_scenario_pack_v0.toml`
Captured_at: `1773247334` vs `1773247443`

Summary:
- `bfs` faster on `3` scenarios
- `rectangular-symmetry-reduction` faster on `2` scenarios
- path-result consistency confirmed on `5/5` scenarios

| Scenario | Family | Slice | bfs slope (us) | rectangular-symmetry-reduction slope (us) | Delta rectangular-symmetry-reduction-bfs (us) | bfs/rectangular-symmetry-reduction speedup | Visited nodes (bfs/rectangular-symmetry-reduction) | Path-cost consistency |
| --- | --- | --- | ---: | ---: | ---: | ---: | --- | --- |
| `corpus-density-96` | `synthetic-density` | `corpus` | `264.94` | `288.42` | `+23.47` | `0.92x` | `6418` / `1648` | `ok` |
| `corpus-rooms-84x60` | `synthetic-rooms` | `corpus` | `128.86` | `224.95` | `+96.09` | `0.57x` | `4698` / `934` | `ok` |
| `corpus-warehouse-96x64` | `structured-warehouse` | `corpus` | `142.84` | `605.17` | `+462.33` | `0.24x` | `5304` / `2311` | `ok` |
| `corpus-gap-wall-128` | `synthetic-chokepoint` | `corpus` | `489.79` | `261.77` | `-228.02` | `1.87x` | `16255` / `569` | `ok` |
| `stress-comb-80x48` | `adversarial-comb` | `stress` | `56.02` | `27.12` | `-28.90` | `2.07x` | `2033` / `80` | `ok` |
