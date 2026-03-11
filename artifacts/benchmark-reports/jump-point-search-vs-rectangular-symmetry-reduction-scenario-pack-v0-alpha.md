# Benchmark Comparison

Pack: `scenario-pack-v0-alpha`
Left: `jump-point-search`
Right: `rectangular-symmetry-reduction`
Command: `cargo bench --bench baseline`
Manifest: `fixtures/benchmark_scenario_pack_v0.toml`
Captured_at: `1773254103` vs `1773254218`

Summary:
- `jump-point-search` faster on `4` scenarios
- `rectangular-symmetry-reduction` faster on `1` scenarios
- path-result consistency confirmed on `5/5` scenarios

| Scenario | Family | Slice | jump-point-search slope (us) | rectangular-symmetry-reduction slope (us) | Delta rectangular-symmetry-reduction-jump-point-search (us) | jump-point-search/rectangular-symmetry-reduction speedup | Visited nodes (jump-point-search/rectangular-symmetry-reduction) | Path-cost consistency |
| --- | --- | --- | ---: | ---: | ---: | ---: | --- | --- |
| `corpus-density-96` | `synthetic-density` | `corpus` | `48.43` | `801.28` | `+752.85` | `0.06x` | `127` / `1648` | `ok` |
| `corpus-rooms-84x60` | `synthetic-rooms` | `corpus` | `1059.19` | `337.77` | `-721.42` | `3.14x` | `4000` / `934` | `ok` |
| `corpus-warehouse-96x64` | `structured-warehouse` | `corpus` | `72.35` | `894.28` | `+821.93` | `0.08x` | `144` / `2311` | `ok` |
| `corpus-gap-wall-128` | `synthetic-chokepoint` | `corpus` | `119.63` | `316.33` | `+196.71` | `0.38x` | `254` / `569` | `ok` |
| `stress-comb-80x48` | `adversarial-comb` | `stress` | `20.47` | `27.05` | `+6.58` | `0.76x` | `60` / `80` | `ok` |
