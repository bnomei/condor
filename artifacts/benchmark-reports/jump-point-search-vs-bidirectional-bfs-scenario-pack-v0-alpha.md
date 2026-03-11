# Benchmark Comparison

Pack: `scenario-pack-v0-alpha`
Left: `jump-point-search`
Right: `bidirectional-bfs`
Command: `cargo bench --bench baseline`
Manifest: `fixtures/benchmark_scenario_pack_v0.toml`
Captured_at: `1773254103` vs `1773254381`

Summary:
- `jump-point-search` faster on `4` scenarios
- `bidirectional-bfs` faster on `1` scenarios
- path-result consistency confirmed on `5/5` scenarios

| Scenario | Family | Slice | jump-point-search slope (us) | bidirectional-bfs slope (us) | Delta bidirectional-bfs-jump-point-search (us) | jump-point-search/bidirectional-bfs speedup | Visited nodes (jump-point-search/bidirectional-bfs) | Path-cost consistency |
| --- | --- | --- | ---: | ---: | ---: | ---: | --- | --- |
| `corpus-density-96` | `synthetic-density` | `corpus` | `48.43` | `223.57` | `+175.14` | `0.22x` | `127` / `5353` | `ok` |
| `corpus-rooms-84x60` | `synthetic-rooms` | `corpus` | `1059.19` | `139.13` | `-920.06` | `7.61x` | `4000` / `4687` | `ok` |
| `corpus-warehouse-96x64` | `structured-warehouse` | `corpus` | `72.35` | `166.24` | `+93.88` | `0.44x` | `144` / `5251` | `ok` |
| `corpus-gap-wall-128` | `synthetic-chokepoint` | `corpus` | `119.63` | `340.77` | `+221.14` | `0.35x` | `254` / `12160` | `ok` |
| `stress-comb-80x48` | `adversarial-comb` | `stress` | `20.47` | `43.19` | `+22.73` | `0.47x` | `60` / `1220` | `ok` |
