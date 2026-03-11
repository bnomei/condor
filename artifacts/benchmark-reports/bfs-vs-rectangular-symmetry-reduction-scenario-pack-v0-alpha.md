# Benchmark Comparison

Pack: `scenario-pack-v0-alpha`
Left: `bfs`
Right: `rectangular-symmetry-reduction`
Command: `cargo bench --bench baseline`
Manifest: `fixtures/benchmark_scenario_pack_v0.toml`
Captured_at: `1773254381` vs `1773258491`

Summary:
- `bfs` faster on `3` scenarios
- `rectangular-symmetry-reduction` faster on `2` scenarios
- path-result consistency confirmed on `5/5` scenarios

| Scenario | Family | Slice | bfs slope (us) | rectangular-symmetry-reduction slope (us) | Delta rectangular-symmetry-reduction-bfs (us) | bfs/rectangular-symmetry-reduction speedup | Visited nodes (bfs/rectangular-symmetry-reduction) | Path-cost consistency |
| --- | --- | --- | ---: | ---: | ---: | ---: | --- | --- |
| `corpus-density-96` | `synthetic-density` | `corpus` | `243.36` | `264.37` | `+21.01` | `0.92x` | `6418` / `1648` | `ok` |
| `corpus-rooms-84x60` | `synthetic-rooms` | `corpus` | `123.96` | `182.72` | `+58.75` | `0.68x` | `4698` / `934` | `ok` |
| `corpus-warehouse-96x64` | `structured-warehouse` | `corpus` | `140.67` | `510.82` | `+370.15` | `0.28x` | `5304` / `2311` | `ok` |
| `corpus-gap-wall-128` | `synthetic-chokepoint` | `corpus` | `451.39` | `225.88` | `-225.51` | `2.00x` | `16255` / `569` | `ok` |
| `stress-comb-80x48` | `adversarial-comb` | `stress` | `61.05` | `37.69` | `-23.37` | `1.62x` | `2033` / `80` | `ok` |
