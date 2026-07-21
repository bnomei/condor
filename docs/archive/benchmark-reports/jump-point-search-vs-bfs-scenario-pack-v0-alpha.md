# Benchmark Comparison

Pack: `scenario-pack-v0-alpha`
Left: `jump-point-search`
Right: `bfs`
Command: `cargo bench --bench baseline`
Manifest: `fixtures/benchmark_scenario_pack_v0.toml`
Captured_at: `1773254103` vs `1773254381`

Summary:
- `jump-point-search` faster on `4` scenarios
- `bfs` faster on `1` scenarios
- path-result consistency confirmed on `5/5` scenarios

| Scenario | Family | Slice | jump-point-search slope (us) | bfs slope (us) | Delta bfs-jump-point-search (us) | jump-point-search/bfs speedup | Visited nodes (jump-point-search/bfs) | Path-cost consistency |
| --- | --- | --- | ---: | ---: | ---: | ---: | --- | --- |
| `corpus-density-96` | `synthetic-density` | `corpus` | `48.43` | `243.36` | `+194.93` | `0.20x` | `127` / `6418` | `ok` |
| `corpus-rooms-84x60` | `synthetic-rooms` | `corpus` | `1059.19` | `123.96` | `-935.23` | `8.54x` | `4000` / `4698` | `ok` |
| `corpus-warehouse-96x64` | `structured-warehouse` | `corpus` | `72.35` | `140.67` | `+68.32` | `0.51x` | `144` / `5304` | `ok` |
| `corpus-gap-wall-128` | `synthetic-chokepoint` | `corpus` | `119.63` | `451.39` | `+331.77` | `0.27x` | `254` / `16255` | `ok` |
| `stress-comb-80x48` | `adversarial-comb` | `stress` | `20.47` | `61.05` | `+40.59` | `0.34x` | `60` / `2033` | `ok` |
