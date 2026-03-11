# Benchmark Comparison

Pack: `scenario-pack-v0-alpha`
Left: `bfs`
Right: `rectangular-symmetry-reduction`
Command: `cargo bench --bench baseline`
Manifest: `fixtures/benchmark_scenario_pack_v0.toml`
Captured_at: `1773252078` vs `1773252078`

Summary:
- `bfs` faster on `3` scenarios
- `rectangular-symmetry-reduction` faster on `2` scenarios
- path-result consistency confirmed on `5/5` scenarios

| Scenario | Family | Slice | bfs slope (us) | rectangular-symmetry-reduction slope (us) | Delta rectangular-symmetry-reduction-bfs (us) | bfs/rectangular-symmetry-reduction speedup | Visited nodes (bfs/rectangular-symmetry-reduction) | Path-cost consistency |
| --- | --- | --- | ---: | ---: | ---: | ---: | --- | --- |
| `corpus-density-96` | `synthetic-density` | `corpus` | `248.98` | `483.56` | `+234.58` | `0.51x` | `6418` / `1648` | `ok` |
| `corpus-rooms-84x60` | `synthetic-rooms` | `corpus` | `128.83` | `275.24` | `+146.42` | `0.47x` | `4698` / `934` | `ok` |
| `corpus-warehouse-96x64` | `structured-warehouse` | `corpus` | `141.18` | `1109.02` | `+967.84` | `0.13x` | `5304` / `2311` | `ok` |
| `corpus-gap-wall-128` | `synthetic-chokepoint` | `corpus` | `758.11` | `248.05` | `-510.06` | `3.06x` | `16255` / `569` | `ok` |
| `stress-comb-80x48` | `adversarial-comb` | `stress` | `53.27` | `25.77` | `-27.51` | `2.07x` | `2033` / `80` | `ok` |
