# C043 Weighted A* Plateau-Run Guidance Revert

Captured for `pathfinding-algorithm-bakeoff/C043`.

## Hypothesis

If weighted `AStar` only switches to cost-first equal-`f` ordering after a
long low-churn goal-cost plateau appears, then it should recover the clean
comb-like weighted loss slice without reopening the broader regressions from
`C041`.

## Validation

- `cargo test`
- `cargo check --benches`
- `cargo bench --bench baseline astar/`
- `cargo run --example capture_benchmark_report -- weighted astar`
- `cargo run --example compare_benchmark_reports -- artifacts/benchmark-reports/astar-weighted-benchmark-pack-v0-alpha.json artifacts/benchmark-reports/dijkstra-weighted-benchmark-pack-v0-alpha.json artifacts/benchmark-reports/astar-vs-dijkstra-weighted-benchmark-pack-v0-alpha.md`
- `cargo run --example inspect_weighted_astar -- weighted-warehouse-lanes-24x18 loops/pathfinding-algorithm-bakeoff/artifacts/C043-weighted-warehouse-lanes-24x18-diagnostics.md`
- `cargo run --example inspect_weighted_astar -- weighted-comb-trap-20x10 loops/pathfinding-algorithm-bakeoff/artifacts/C043-weighted-comb-trap-20x10-diagnostics.md`
- `cargo run --example inspect_weighted_astar -- weighted-ridge-bands-24x24 loops/pathfinding-algorithm-bakeoff/artifacts/C043-weighted-ridge-bands-24x24-diagnostics.md`
- `cargo run --example capture_benchmark_report -- uniform astar /tmp/weighted-astar-plateau-run-uniform-control.json`
- compare canonical uniform `AStar` report vs temporary uniform-control report on `scenario_id`, `visited_nodes`, and `path_cost`

## Results

Candidate weighted wave versus refreshed `Dijkstra`:

| Scenario | Candidate `AStar` slope (us) | `Dijkstra` slope (us) | Candidate visited nodes | `Dijkstra` visited nodes | Standing |
| --- | ---: | ---: | ---: | ---: | --- |
| `weighted-detour-7x3` | `0.62` | `0.78` | `9` | `17` | keep win |
| `weighted-gap-wall-9x9` | `1.82` | `1.96` | `33` | `50` | keep win |
| `weighted-terrain-bands-12x12` | `5.97` | `5.47` | `100` | `144` | regress |
| `weighted-ridge-bands-24x24` | `9.52` | `26.07` | `164` | `513` | keep win |
| `weighted-warehouse-lanes-24x18` | `19.05` | `15.14` | `301` | `360` | target loss remains |
| `weighted-comb-trap-20x10` | `7.72` | `5.82` | `143` | `152` | target loss remains |

Candidate versus restored pre-guidance weighted `AStar` baseline:

| Scenario | Candidate `AStar` slope / visited | Restored `AStar` slope / visited | Effect |
| --- | --- | --- | --- |
| `weighted-detour-7x3` | `0.62 us / 9` | `0.54 us / 9` | regress |
| `weighted-gap-wall-9x9` | `1.82 us / 33` | `1.56 us / 33` | regress |
| `weighted-terrain-bands-12x12` | `5.97 us / 100` | `4.98 us / 100` | regress |
| `weighted-ridge-bands-24x24` | `9.52 us / 164` | `8.23 us / 164` | regress |
| `weighted-warehouse-lanes-24x18` | `19.05 us / 301` | `16.20 us / 301` | regress |
| `weighted-comb-trap-20x10` | `7.72 us / 143` | `7.04 us / 143` | regress |

Weighted diagnostics:

- `weighted-comb-trap-20x10` did activate the new gate, but only at the
  already-known goal-cost plateau: trigger `f = 37`, longest same-`f` run
  `124`, stale pops `0`, and the runtime still stayed slower than `Dijkstra`.
- `weighted-warehouse-lanes-24x18` did not activate the gate: stale pops `65`,
  longest same-`f` run `198`, goal-cost plateau pops `1`.
- `weighted-ridge-bands-24x24` stayed off as intended: longest same-`f` run
  `66`, stale pops `0`, goal-cost plateau pops `66`.

Uniform control:

- The temporary uniform-control report matched the canonical uniform `AStar`
  report exactly on `scenario_id`, `visited_nodes`, and `path_cost` for all
  `5/5` frozen uniform scenarios.

## Observations

- The new gate is narrow enough to preserve uniform control, but it is too late
  to matter on the comb slice. Activation happens on the goal-cost plateau
  after the search surface is already effectively committed.
- The warehouse slice remains unresolved because its failure mode is not a
  clean goal-cost plateau; it is still a stale-pop and heuristic-slack problem.
- The packet is not keepable because it reduces the widened weighted standing
  from the restored `4/6` `AStar` lead back to a `3/3` split and makes every
  weighted scenario slower than the restored baseline despite identical
  visited-node and path-cost shapes.

## Decision

- Revert `weighted-astar-plateau-run-guidance-v0`.
- Preserve the failed-wave evidence in:
  - `loops/pathfinding-algorithm-bakeoff/artifacts/C043-astar-weighted-benchmark-pack-v0-candidate.json`
  - `loops/pathfinding-algorithm-bakeoff/artifacts/C043-astar-vs-dijkstra-weighted-benchmark-pack-v0-candidate.md`
  - `loops/pathfinding-algorithm-bakeoff/artifacts/C043-astar-uniform-control.json`
  - `loops/pathfinding-algorithm-bakeoff/artifacts/C043-weighted-warehouse-lanes-24x18-diagnostics.md`
  - `loops/pathfinding-algorithm-bakeoff/artifacts/C043-weighted-comb-trap-20x10-diagnostics.md`
  - `loops/pathfinding-algorithm-bakeoff/artifacts/C043-weighted-ridge-bands-24x24-diagnostics.md`
- Restore the canonical weighted `AStar` report and weighted comparison
  markdown to the pre-guidance baseline.
- Reopen weighted follow-up selection with the next question narrowed to the
  warehouse-like stale-pop/slack slice rather than another comb-like
  plateau-trigger packet.
