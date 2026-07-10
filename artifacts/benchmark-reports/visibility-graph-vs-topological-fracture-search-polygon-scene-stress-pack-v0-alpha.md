# Benchmark Comparison

Pack: `polygon-scene-stress-pack-v0-alpha`
Left: `visibility-graph`
Right: `topological-fracture-search`
Command: `cargo bench --bench baseline`
Manifest: `fixtures/polygon_scene_stress_pack_v0.toml`
Captured_at: `1783641643` vs `1783641643`

Summary:
- `visibility-graph` faster on `13` scenarios
- `topological-fracture-search` faster on `4` scenarios
- path-result consistency confirmed on `17/17` scenarios

| Scenario | Family | Slice | visibility-graph slope (us) | topological-fracture-search slope (us) | Delta topological-fracture-search-visibility-graph (us) | visibility-graph/topological-fracture-search speedup | Visited nodes (visibility-graph/topological-fracture-search) | Path-cost consistency |
| --- | --- | --- | ---: | ---: | ---: | ---: | --- | --- |
| `macro-boulder-detour` | `macro-boulder-open` | `reachable` | `4.40` | `23.28` | `+18.88` | `0.19x` | `6` / `2` | `ok` |
| `macro-two-boulder-corridor` | `macro-boulder-open` | `reachable` | `10.24` | `91.45` | `+81.21` | `0.11x` | `6` / `5` | `ok` |
| `u-trap-escape-south` | `u-trap-arena` | `reachable` | `21.48` | `158.04` | `+136.56` | `0.14x` | `10` / `2` | `ok` |
| `u-trap-escape-east` | `u-trap-arena` | `reachable` | `21.28` | `112.14` | `+90.86` | `0.19x` | `8` / `2` | `ok` |
| `pillar-forest-sparse` | `pillar-forest` | `reachable` | `151.45` | `2.30` | `-149.15` | `65.72x` | `18` / `1` | `ok` |
| `pillar-forest-dense` | `pillar-forest` | `reachable` | `979.87` | `132.09` | `-847.79` | `7.42x` | `30` / `2` | `ok` |
| `repeated-static-goal-mid` | `repeated-query-static` | `reachable` | `4.83` | `23.39` | `+18.56` | `0.21x` | `6` / `2` | `ok` |
| `repeated-static-goal-north` | `repeated-query-static` | `reachable` | `4.78` | `25.19` | `+20.41` | `0.19x` | `6` / `2` | `ok` |
| `stress-vertical-wall` | `stress-no-path` | `no-path` | `1.01` | `1.87` | `+0.86` | `0.54x` | `1` / `1` | `ok` |
| `stress-horizontal-wall` | `stress-no-path` | `no-path` | `0.99` | `2.36` | `+1.37` | `0.42x` | `1` / `1` | `ok` |
| `pillar-forest-dense-v2` | `pillar-forest` | `reachable` | `491.55` | `387.90` | `-103.66` | `1.27x` | `26` / `3` | `ok` |
| `pillar-forest-dense-v3` | `pillar-forest` | `reachable` | `3700.58` | `1378.30` | `-2322.28` | `2.68x` | `50` / `4` | `ok` |
| `macro-boulder-triple` | `macro-boulder-open` | `reachable` | `64.53` | `220.25` | `+155.72` | `0.29x` | `10` / `5` | `ok` |
| `u-trap-deep` | `u-trap-arena` | `reachable` | `22.52` | `134.36` | `+111.84` | `0.17x` | `10` / `2` | `ok` |
| `slalom-three` | `poly-slalom` | `reachable` | `32.37` | `322.14` | `+289.77` | `0.10x` | `8` / `6` | `ok` |
| `repeated-static-goal-south` | `repeated-query-static` | `reachable` | `4.67` | `34.66` | `+30.00` | `0.13x` | `6` / `2` | `ok` |
| `repeated-static-goal-east` | `repeated-query-static` | `reachable` | `5.02` | `24.65` | `+19.63` | `0.20x` | `6` / `2` | `ok` |
