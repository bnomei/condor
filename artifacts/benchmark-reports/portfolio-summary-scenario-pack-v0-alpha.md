# Benchmark Portfolio Summary

Pack: `scenario-pack-v0-alpha`
Algorithms: `bfs`, `astar`, `bidirectional-bfs`
Command: `cargo bench --bench baseline`
Manifest: `fixtures/benchmark_scenario_pack_v0.toml`
Captured_at: `bfs`: `1773242963`, `astar`: `1773242963`, `bidirectional-bfs`: `1773242963`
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
| `corpus-density-96` | `synthetic-density` | `corpus` | `astar` | `14.68` | `astar` 14.68 us (191 nodes) < `bidirectional-bfs` 227.37 us (5353 nodes) < `bfs` 254.39 us (6418 nodes) | `ok` |
| `corpus-rooms-84x60` | `synthetic-rooms` | `corpus` | `bfs` | `132.73` | `bfs` 132.73 us (4698 nodes) < `bidirectional-bfs` 138.64 us (4687 nodes) < `astar` 356.39 us (4000 nodes) | `ok` |
| `corpus-warehouse-96x64` | `structured-warehouse` | `corpus` | `astar` | `14.11` | `astar` 14.11 us (159 nodes) < `bfs` 149.35 us (5304 nodes) < `bidirectional-bfs` 161.09 us (5251 nodes) | `ok` |
| `corpus-gap-wall-128` | `synthetic-chokepoint` | `corpus` | `astar` | `22.71` | `astar` 22.71 us (255 nodes) < `bidirectional-bfs` 355.21 us (12160 nodes) < `bfs` 440.64 us (16255 nodes) | `ok` |
| `stress-comb-80x48` | `adversarial-comb` | `stress` | `astar` | `6.23` | `astar` 6.23 us (80 nodes) < `bidirectional-bfs` 39.77 us (1220 nodes) < `bfs` 60.60 us (2033 nodes) | `ok` |
