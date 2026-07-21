# Benchmark Candidate Wave

Pack: `weighted-benchmark-pack-v0-alpha`
Algorithm: `astar`
Baseline label: `alpha`
Candidate label: `c039-cost-first`
Command: `cargo bench --bench baseline`
Manifest: `fixtures/weighted_benchmark_scenario_pack_v0.toml`
Captured_at: `1773329191` vs `1773323639`

Summary:
- `c039-cost-first` faster on `2` scenarios
- `alpha` faster on `4` scenarios
- path-result consistency confirmed on `6/6` scenarios

| Scenario | Family | Slice | alpha slope (us) | c039-cost-first slope (us) | Delta c039-cost-first-alpha (us) | c039-cost-first/alpha ratio | Visited nodes (alpha/c039-cost-first) | Path-cost consistency |
| --- | --- | --- | ---: | ---: | ---: | ---: | --- | --- |
| `weighted-detour-7x3` | `weighted-detour` | `corpus` | `0.54` | `0.85` | `+0.31` | `1.58x` | `9` / `16` | `ok` |
| `weighted-gap-wall-9x9` | `weighted-chokepoint` | `corpus` | `1.56` | `1.79` | `+0.24` | `1.15x` | `33` / `41` | `ok` |
| `weighted-terrain-bands-12x12` | `structured-terrain` | `corpus` | `4.98` | `6.43` | `+1.45` | `1.29x` | `100` / `144` | `ok` |
| `weighted-ridge-bands-24x24` | `weighted-ridge-bands` | `corpus` | `8.23` | `9.87` | `+1.64` | `1.20x` | `164` / `198` | `ok` |
| `weighted-warehouse-lanes-24x18` | `weighted-warehouse-lanes` | `corpus` | `16.20` | `15.61` | `-0.58` | `0.96x` | `301` / `334` | `ok` |
| `weighted-comb-trap-20x10` | `weighted-heuristic-traps` | `stress` | `7.04` | `6.14` | `-0.90` | `0.87x` | `143` / `144` | `ok` |
