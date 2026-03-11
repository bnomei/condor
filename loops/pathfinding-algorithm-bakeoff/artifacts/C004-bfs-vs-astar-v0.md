# C004 BFS vs A* Comparison

Captured for `pathfinding-algorithm-bakeoff/C004`.

## Inputs

- Scenario pack: `fixtures/benchmark_scenario_pack_v0.toml`
- Benchmark command: `cargo bench --bench baseline`
- Canonical reports:
  - `artifacts/benchmark-reports/bfs-scenario-pack-v0-alpha.json`
  - `artifacts/benchmark-reports/astar-scenario-pack-v0-alpha.json`

## Results

| Scenario | BFS slope (us) | A* slope (us) | Faster | A*/BFS runtime | BFS visited | A* visited |
| --- | ---: | ---: | --- | ---: | ---: | ---: |
| `corpus-density-96` | `283.18` | `178.71` | `A*` | `0.63x` | `6418` | `1653` |
| `corpus-rooms-84x60` | `152.80` | `274.06` | `BFS` | `1.79x` | `4698` | `4520` |
| `corpus-warehouse-96x64` | `167.74` | `396.89` | `BFS` | `2.37x` | `5304` | `5304` |
| `corpus-gap-wall-128` | `466.82` | `916.98` | `BFS` | `1.96x` | `16255` | `12161` |
| `stress-comb-80x48` | `59.79` | `6.61` | `A*` | `0.11x` | `2033` | `80` |

## Observations

- `AStar` preserves path cost on every scenario while reducing or matching visited nodes everywhere in this wave.
- That search reduction only converts into runtime wins on `corpus-density-96` and `stress-comb-80x48`.
- On `corpus-rooms-84x60`, `corpus-warehouse-96x64`, and `corpus-gap-wall-128`, the current A* frontier overhead dominates the node-reduction benefit.
- `corpus-warehouse-96x64` is the clearest diagnostic case: `AStar` visits exactly as many nodes as BFS but takes about `2.37x` longer.

## Decision

- Keep `AStar` as a valid alternate algorithm.
- Do not promote it as a general runtime winner yet.
- The next algorithm loop should focus on A* frontier/data-structure overhead and heuristic/tie-breaking behavior before adding another algorithm family.
