# Benchmark Comparison

Pack: `scenario-pack-v0-alpha`
Left: `bidirectional-bfs`
Right: `rectangular-symmetry-reduction`
Command: `cargo bench --bench baseline`
Manifest: `fixtures/benchmark_scenario_pack_v0.toml`
Captured_at: `1773247342` vs `1773247443`

Summary:
- `bidirectional-bfs` faster on `3` scenarios
- `rectangular-symmetry-reduction` faster on `2` scenarios
- path-result consistency confirmed on `5/5` scenarios

| Scenario | Family | Slice | bidirectional-bfs slope (us) | rectangular-symmetry-reduction slope (us) | Delta rectangular-symmetry-reduction-bidirectional-bfs (us) | bidirectional-bfs/rectangular-symmetry-reduction speedup | Visited nodes (bidirectional-bfs/rectangular-symmetry-reduction) | Path-cost consistency |
| --- | --- | --- | ---: | ---: | ---: | ---: | --- | --- |
| `corpus-density-96` | `synthetic-density` | `corpus` | `223.36` | `288.42` | `+65.06` | `0.77x` | `5353` / `1648` | `ok` |
| `corpus-rooms-84x60` | `synthetic-rooms` | `corpus` | `138.63` | `224.95` | `+86.33` | `0.62x` | `4687` / `934` | `ok` |
| `corpus-warehouse-96x64` | `structured-warehouse` | `corpus` | `155.42` | `605.17` | `+449.75` | `0.26x` | `5251` / `2311` | `ok` |
| `corpus-gap-wall-128` | `synthetic-chokepoint` | `corpus` | `335.17` | `261.77` | `-73.40` | `1.28x` | `12160` / `569` | `ok` |
| `stress-comb-80x48` | `adversarial-comb` | `stress` | `40.26` | `27.12` | `-13.14` | `1.48x` | `1220` / `80` | `ok` |
