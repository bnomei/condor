# Benchmark Portfolio Summary

Pack: `weighted-benchmark-pack-v0-alpha`
Algorithms: `astar`, `dijkstra`
Command: `cargo bench --bench baseline`
Manifest: `fixtures/weighted_benchmark_scenario_pack_v0.toml`
Captured_at: `astar`: `1773329191`, `dijkstra`: `1773325202`
Scenario count: `6`

## Overall Wins

| Algorithm | Scenario wins |
| --- | ---: |
| `astar` | `4` |
| `dijkstra` | `2` |

## Family Winners

| Family | Scenarios | Win counts | Current leader |
| --- | ---: | --- | --- |
| `structured-terrain` | `1` | `astar`: 1, `dijkstra`: 0 | `astar` |
| `weighted-chokepoint` | `1` | `astar`: 1, `dijkstra`: 0 | `astar` |
| `weighted-detour` | `1` | `astar`: 1, `dijkstra`: 0 | `astar` |
| `weighted-heuristic-traps` | `1` | `dijkstra`: 1, `astar`: 0 | `dijkstra` |
| `weighted-ridge-bands` | `1` | `astar`: 1, `dijkstra`: 0 | `astar` |
| `weighted-warehouse-lanes` | `1` | `dijkstra`: 1, `astar`: 0 | `dijkstra` |

## Scenario Winners

| Scenario | Family | Slice | Winner | Winning slope (us) | Ranking | Path-cost consistency |
| --- | --- | --- | --- | ---: | --- | --- |
| `weighted-detour-7x3` | `weighted-detour` | `corpus` | `astar` | `0.54` | `astar` 0.54 us (9 nodes) < `dijkstra` 0.78 us (17 nodes) | `ok` |
| `weighted-gap-wall-9x9` | `weighted-chokepoint` | `corpus` | `astar` | `1.56` | `astar` 1.56 us (33 nodes) < `dijkstra` 1.96 us (50 nodes) | `ok` |
| `weighted-terrain-bands-12x12` | `structured-terrain` | `corpus` | `astar` | `4.98` | `astar` 4.98 us (100 nodes) < `dijkstra` 5.47 us (144 nodes) | `ok` |
| `weighted-ridge-bands-24x24` | `weighted-ridge-bands` | `corpus` | `astar` | `8.23` | `astar` 8.23 us (164 nodes) < `dijkstra` 26.07 us (513 nodes) | `ok` |
| `weighted-warehouse-lanes-24x18` | `weighted-warehouse-lanes` | `corpus` | `dijkstra` | `15.14` | `dijkstra` 15.14 us (360 nodes) < `astar` 16.20 us (301 nodes) | `ok` |
| `weighted-comb-trap-20x10` | `weighted-heuristic-traps` | `stress` | `dijkstra` | `5.82` | `dijkstra` 5.82 us (152 nodes) < `astar` 7.04 us (143 nodes) | `ok` |
