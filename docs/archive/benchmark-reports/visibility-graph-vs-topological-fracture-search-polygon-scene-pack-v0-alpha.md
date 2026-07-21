# Benchmark Comparison

Pack: `polygon-scene-pack-v0-alpha`
Left: `visibility-graph`
Right: `topological-fracture-search`
Command: `cargo bench --bench baseline`
Manifest: `fixtures/polygon_scene_pack_v0.toml`
Captured_at: `1773389852` vs `1773389858`

Summary:
- `visibility-graph` faster on `6` scenarios
- `topological-fracture-search` faster on `0` scenarios
- path-result consistency confirmed on `6/6` scenarios

| Scenario | Family | Slice | visibility-graph slope (us) | topological-fracture-search slope (us) | Delta topological-fracture-search-visibility-graph (us) | visibility-graph/topological-fracture-search speedup | Visited nodes (visibility-graph/topological-fracture-search) | Path-cost consistency |
| --- | --- | --- | ---: | ---: | ---: | ---: | --- | --- |
| `starter-straight-line` | `starter-open` | `reachable` | `0.23` | `0.24` | `+0.01` | `0.94x` | `2` / `1` | `ok` |
| `starter-rectangle-detour` | `starter-detour` | `reachable` | `11.24` | `23.82` | `+12.58` | `0.47x` | `6` / `2` | `ok` |
| `starter-double-rectangle-slalom` | `starter-multi-obstacle` | `reachable` | `21.85` | `42.14` | `+20.29` | `0.52x` | `6` / `3` | `ok` |
| `starter-top-cap-detour` | `starter-boundary-detour` | `reachable` | `3.63` | `7.58` | `+3.95` | `0.48x` | `4` / `2` | `ok` |
| `starter-vertical-separator` | `starter-no-path` | `no-path` | `1.39` | `2.10` | `+0.71` | `0.66x` | `1` / `1` | `ok` |
| `starter-horizontal-separator` | `starter-no-path-horizontal` | `no-path` | `1.74` | `2.06` | `+0.32` | `0.84x` | `1` / `1` | `ok` |
