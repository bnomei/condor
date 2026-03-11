# Benchmark Comparison

Pack: `scenario-pack-v0-alpha`
Left: `bidirectional-bfs`
Right: `rectangular-symmetry-reduction`
Command: `cargo bench --bench baseline`
Manifest: `fixtures/benchmark_scenario_pack_v0.toml`
Captured_at: `1773252078` vs `1773252078`

Summary:
- `bidirectional-bfs` faster on `2` scenarios
- `rectangular-symmetry-reduction` faster on `3` scenarios
- path-result consistency confirmed on `5/5` scenarios

| Scenario | Family | Slice | bidirectional-bfs slope (us) | rectangular-symmetry-reduction slope (us) | Delta rectangular-symmetry-reduction-bidirectional-bfs (us) | bidirectional-bfs/rectangular-symmetry-reduction speedup | Visited nodes (bidirectional-bfs/rectangular-symmetry-reduction) | Path-cost consistency |
| --- | --- | --- | ---: | ---: | ---: | ---: | --- | --- |
| `corpus-density-96` | `synthetic-density` | `corpus` | `531.74` | `483.56` | `-48.18` | `1.10x` | `5353` / `1648` | `ok` |
| `corpus-rooms-84x60` | `synthetic-rooms` | `corpus` | `147.65` | `275.24` | `+127.59` | `0.54x` | `4687` / `934` | `ok` |
| `corpus-warehouse-96x64` | `structured-warehouse` | `corpus` | `175.18` | `1109.02` | `+933.84` | `0.16x` | `5251` / `2311` | `ok` |
| `corpus-gap-wall-128` | `synthetic-chokepoint` | `corpus` | `337.44` | `248.05` | `-89.39` | `1.36x` | `12160` / `569` | `ok` |
| `stress-comb-80x48` | `adversarial-comb` | `stress` | `41.78` | `25.77` | `-16.01` | `1.62x` | `1220` / `80` | `ok` |
