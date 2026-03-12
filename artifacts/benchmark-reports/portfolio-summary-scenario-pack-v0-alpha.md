# Benchmark Portfolio Summary

Pack: `scenario-pack-v0-alpha`
Algorithms: `bfs`, `astar`, `bidirectional-bfs`
Command: `cargo bench --bench baseline`
Manifest: `fixtures/benchmark_scenario_pack_v0.toml`
Captured_at: `bfs`: `1773254381`, `astar`: `1773254218`, `bidirectional-bfs`: `1773254381`
Scenario count: `5`

## Overall Wins

| Algorithm | Scenario wins |
| --- | ---: |
| `astar` | `4` |
| `bfs` | `1` |
| `bidirectional-bfs` | `0` |

## Family Winners

| Family | Scenarios | Win counts | Current leader |
| --- | ---: | --- | --- |
| `adversarial-comb` | `1` | `astar`: 1, `bfs`: 0, `bidirectional-bfs`: 0 | `astar` |
| `structured-warehouse` | `1` | `astar`: 1, `bfs`: 0, `bidirectional-bfs`: 0 | `astar` |
| `synthetic-chokepoint` | `1` | `astar`: 1, `bfs`: 0, `bidirectional-bfs`: 0 | `astar` |
| `synthetic-density` | `1` | `astar`: 1, `bfs`: 0, `bidirectional-bfs`: 0 | `astar` |
| `synthetic-rooms` | `1` | `bfs`: 1, `astar`: 0, `bidirectional-bfs`: 0 | `bfs` |

## Scenario Winners

| Scenario | Family | Slice | Winner | Winning slope (us) | Ranking | Path-cost consistency |
| --- | --- | --- | --- | ---: | --- | --- |
| `corpus-density-96` | `synthetic-density` | `corpus` | `astar` | `53.84` | `astar` 53.84 us (191 nodes) < `bidirectional-bfs` 223.57 us (5353 nodes) < `bfs` 243.36 us (6418 nodes) | `ok` |
| `corpus-rooms-84x60` | `synthetic-rooms` | `corpus` | `bfs` | `123.96` | `bfs` 123.96 us (4698 nodes) < `bidirectional-bfs` 139.13 us (4687 nodes) < `astar` 1860.29 us (4000 nodes) | `ok` |
| `corpus-warehouse-96x64` | `structured-warehouse` | `corpus` | `astar` | `57.69` | `astar` 57.69 us (159 nodes) < `bfs` 140.67 us (5304 nodes) < `bidirectional-bfs` 166.24 us (5251 nodes) | `ok` |
| `corpus-gap-wall-128` | `synthetic-chokepoint` | `corpus` | `astar` | `128.54` | `astar` 128.54 us (255 nodes) < `bidirectional-bfs` 340.77 us (12160 nodes) < `bfs` 451.39 us (16255 nodes) | `ok` |
| `stress-comb-80x48` | `adversarial-comb` | `stress` | `astar` | `38.82` | `astar` 38.82 us (80 nodes) < `bidirectional-bfs` 43.19 us (1220 nodes) < `bfs` 61.05 us (2033 nodes) | `ok` |
