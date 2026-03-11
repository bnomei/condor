# Benchmark Comparison

Pack: `scenario-pack-v0-alpha`
Left: `bidirectional-bfs`
Right: `rectangular-symmetry-reduction`
Command: `cargo bench --bench baseline`
Manifest: `fixtures/benchmark_scenario_pack_v0.toml`
Captured_at: `1773254381` vs `1773258491`

Summary:
- `bidirectional-bfs` faster on `3` scenarios
- `rectangular-symmetry-reduction` faster on `2` scenarios
- path-result consistency confirmed on `5/5` scenarios

| Scenario | Family | Slice | bidirectional-bfs slope (us) | rectangular-symmetry-reduction slope (us) | Delta rectangular-symmetry-reduction-bidirectional-bfs (us) | bidirectional-bfs/rectangular-symmetry-reduction speedup | Visited nodes (bidirectional-bfs/rectangular-symmetry-reduction) | Path-cost consistency |
| --- | --- | --- | ---: | ---: | ---: | ---: | --- | --- |
| `corpus-density-96` | `synthetic-density` | `corpus` | `223.57` | `264.37` | `+40.80` | `0.85x` | `5353` / `1648` | `ok` |
| `corpus-rooms-84x60` | `synthetic-rooms` | `corpus` | `139.13` | `182.72` | `+43.59` | `0.76x` | `4687` / `934` | `ok` |
| `corpus-warehouse-96x64` | `structured-warehouse` | `corpus` | `166.24` | `510.82` | `+344.58` | `0.33x` | `5251` / `2311` | `ok` |
| `corpus-gap-wall-128` | `synthetic-chokepoint` | `corpus` | `340.77` | `225.88` | `-114.88` | `1.51x` | `12160` / `569` | `ok` |
| `stress-comb-80x48` | `adversarial-comb` | `stress` | `43.19` | `37.69` | `-5.51` | `1.15x` | `1220` / `80` | `ok` |
