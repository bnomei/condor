# Benchmark Comparison

Pack: `scenario-pack-v0-alpha`
Left: `bfs`
Right: `bidirectional-bfs`
Command: `cargo bench --bench baseline`
Manifest: `fixtures/benchmark_scenario_pack_v0.toml`
Captured_at: `1773242963` vs `1773242963`

Summary:
- `bfs` faster on `2` scenarios
- `bidirectional-bfs` faster on `3` scenarios
- path-result consistency confirmed on `5/5` scenarios

| Scenario | Family | Slice | bfs slope (us) | bidirectional-bfs slope (us) | Delta bidirectional-bfs-bfs (us) | bfs/bidirectional-bfs speedup | Visited nodes (bfs/bidirectional-bfs) | Path-cost consistency |
| --- | --- | --- | ---: | ---: | ---: | ---: | --- | --- |
| `corpus-density-96` | `synthetic-density` | `corpus` | `254.39` | `227.37` | `-27.02` | `1.12x` | `6418` / `5353` | `ok` |
| `corpus-rooms-84x60` | `synthetic-rooms` | `corpus` | `132.73` | `138.64` | `+5.92` | `0.96x` | `4698` / `4687` | `ok` |
| `corpus-warehouse-96x64` | `structured-warehouse` | `corpus` | `149.35` | `161.09` | `+11.74` | `0.93x` | `5304` / `5251` | `ok` |
| `corpus-gap-wall-128` | `synthetic-chokepoint` | `corpus` | `440.64` | `355.21` | `-85.43` | `1.24x` | `16255` / `12160` | `ok` |
| `stress-comb-80x48` | `adversarial-comb` | `stress` | `60.60` | `39.77` | `-20.83` | `1.52x` | `2033` / `1220` | `ok` |
