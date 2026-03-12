# C046 Weighted A* Goal-Bound Pruning Revert

Captured for `pathfinding-algorithm-bakeoff/C046`.

## Hypothesis

If weighted `AStar` keeps the first discovered goal cost as an incumbent upper
bound, then it should cut the warehouse-like post-goal tail revealed by
`weighted-astar-slack-churn-diagnostics-v0` without disturbing the uniform
baseline or the current weighted portfolio shape.

## Validation

- `cargo test`
- `cargo check --benches`
- `cargo bench --bench baseline astar/`
- `cargo run --example capture_benchmark_report -- weighted astar loops/pathfinding-algorithm-bakeoff/artifacts/C046-astar-weighted-benchmark-pack-v0-candidate.json`
- `cargo run --example compare_benchmark_reports -- loops/pathfinding-algorithm-bakeoff/artifacts/C046-astar-weighted-benchmark-pack-v0-candidate.json artifacts/benchmark-reports/dijkstra-weighted-benchmark-pack-v0-alpha.json loops/pathfinding-algorithm-bakeoff/artifacts/C046-astar-vs-dijkstra-weighted-benchmark-pack-v0-candidate.md`
- `cargo run --example capture_benchmark_report -- uniform astar loops/pathfinding-algorithm-bakeoff/artifacts/C046-astar-uniform-control.json`
- `jq -c '.scenarios[] | [.scenario_id, .path_cost, .visited_nodes]' loops/pathfinding-algorithm-bakeoff/artifacts/C046-astar-uniform-control.json artifacts/benchmark-reports/astar-scenario-pack-v0-alpha.json`
- `cargo run --example inspect_weighted_astar -- weighted-warehouse-lanes-24x18 loops/pathfinding-algorithm-bakeoff/artifacts/C046-weighted-warehouse-lanes-24x18-diagnostics.md`
- `cargo run --example inspect_weighted_astar -- weighted-comb-trap-20x10 loops/pathfinding-algorithm-bakeoff/artifacts/C046-weighted-comb-trap-20x10-diagnostics.md`
- `cargo run --example inspect_weighted_astar -- weighted-ridge-bands-24x24 loops/pathfinding-algorithm-bakeoff/artifacts/C046-weighted-ridge-bands-24x24-diagnostics.md`

## Results

Candidate weighted standing against canonical `Dijkstra`:

- `AStar` still faster on `4/6` weighted scenarios.
- `Dijkstra` still faster on `2/6` weighted scenarios.
- Weighted path-cost consistency stayed `6/6`.

Candidate weighted runtime versus the restored weighted `AStar` baseline:

| Scenario | Restored `AStar` (us) | Candidate (us) | Candidate visited | Restored visited | Decision signal |
| --- | ---: | ---: | ---: | ---: | --- |
| `weighted-detour-7x3` | `0.54` | `0.56` | `8` | `9` | slower despite 1 fewer visit |
| `weighted-gap-wall-9x9` | `1.56` | `1.61` | `32` | `33` | slower despite 1 fewer visit |
| `weighted-terrain-bands-12x12` | `4.98` | `5.42` | `99` | `100` | slower despite 1 fewer visit |
| `weighted-ridge-bands-24x24` | `8.23` | `11.75` | `163` | `164` | much slower despite 1 fewer visit |
| `weighted-warehouse-lanes-24x18` | `16.20` | `17.13` | `300` | `301` | target slice still loses |
| `weighted-comb-trap-20x10` | `7.04` | `7.37` | `142` | `143` | target slice still loses |

Targeted diagnostics:

- `weighted-warehouse-lanes-24x18` still keeps almost the whole target failure
  mode: first goal discovery after `70` visited nodes, then `230` more visited
  nodes and `65` stale pops after discovery, with only `48`
  incumbent-pruned relaxations (`4.81%`).
- `weighted-comb-trap-20x10` still loses while showing `0`
  incumbent-pruned relaxations; the candidate does not actually engage on the
  comb slice beyond the final incumbent cutoff.
- `weighted-ridge-bands-24x24` remains a win, but the bound only prunes `1`
  relaxation (`0.16%`), which is not enough to justify the broader weighted
  runtime overhead.

Uniform control:

- The candidate preserved uniform `scenario_id`, `path_cost`, and
  `visited_nodes` on all `5/5` frozen-pack scenarios relative to the canonical
  uniform `AStar` report.

## Decision

- Revert `weighted-astar-goal-bound-pruning-v0`.
- Keep the candidate artifacts under `loops/pathfinding-algorithm-bakeoff/artifacts/C046-*` as failed-wave evidence.
- Restore the pre-candidate weighted `AStar` implementation and diagnostics surface.
- Reopen weighted selection instead of promoting another post-goal incumbent-bound packet directly.
