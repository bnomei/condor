# C041 Weighted A* Guidance Revert

Captured for `pathfinding-algorithm-bakeoff/C041`.

## Hypothesis

If the positive `C039` equal-`f` cost-first signal is gated to weighted mode
only, then `AStar` should recover the two current widened-pack weighted loss
slices without disturbing the frozen uniform `AStar` baseline.

## Validation

- `cargo test`
- `cargo check --benches`
- `cargo bench --bench baseline astar/`
- `cargo run --example capture_benchmark_report -- weighted astar artifacts/benchmark-reports/astar-weighted-benchmark-pack-v0-alpha.json`
- `cargo run --example compare_benchmark_reports -- artifacts/benchmark-reports/astar-weighted-benchmark-pack-v0-alpha.json artifacts/benchmark-reports/dijkstra-weighted-benchmark-pack-v0-alpha.json loops/pathfinding-algorithm-bakeoff/artifacts/C041-astar-vs-dijkstra-weighted-benchmark-pack-v0-candidate.md`
- `cargo run --example inspect_weighted_astar -- weighted-warehouse-lanes-24x18`
- `cargo run --example inspect_weighted_astar -- weighted-comb-trap-20x10`
- `cargo run --example capture_benchmark_report -- uniform astar /tmp/weighted-astar-guidance-uniform-control.json`
- `cargo bench --bench baseline dijkstra/`
- `cargo run --example capture_benchmark_report -- weighted dijkstra artifacts/benchmark-reports/dijkstra-weighted-benchmark-pack-v0-alpha.json`
- `cargo run --example compare_benchmark_reports -- artifacts/benchmark-reports/astar-weighted-benchmark-pack-v0-alpha.json artifacts/benchmark-reports/dijkstra-weighted-benchmark-pack-v0-alpha.json artifacts/benchmark-reports/astar-vs-dijkstra-weighted-benchmark-pack-v0-alpha.md`
- `diff -u <(jq ...) <(jq ...)` on canonical uniform `AStar` report vs temporary uniform-control report for scenario id, `visited_nodes`, and `path_cost`

## Results

Candidate weighted wave versus refreshed `Dijkstra`:

| Scenario | Candidate `AStar` slope (us) | `Dijkstra` slope (us) | Candidate visited nodes | `Dijkstra` visited nodes | Standing |
| --- | ---: | ---: | ---: | ---: | --- |
| `weighted-detour-7x3` | `0.80` | `0.78` | `16` | `17` | regress |
| `weighted-gap-wall-9x9` | `1.90` | `1.96` | `41` | `50` | keep win |
| `weighted-terrain-bands-12x12` | `6.23` | `5.47` | `144` | `144` | regress |
| `weighted-ridge-bands-24x24` | `10.55` | `26.07` | `198` | `513` | keep win |
| `weighted-warehouse-lanes-24x18` | `15.76` | `15.14` | `334` | `360` | improved but still loss |
| `weighted-comb-trap-20x10` | `5.77` | `5.82` | `144` | `152` | flips to win |

Candidate versus restored pre-guidance `AStar` baseline:

| Scenario | Candidate `AStar` slope / visited | Restored `AStar` slope / visited | Effect |
| --- | --- | --- | --- |
| `weighted-detour-7x3` | `0.80 us / 16` | `0.54 us / 9` | regress |
| `weighted-gap-wall-9x9` | `1.90 us / 41` | `1.57 us / 33` | regress |
| `weighted-terrain-bands-12x12` | `6.23 us / 144` | `5.07 us / 100` | regress |
| `weighted-ridge-bands-24x24` | `10.55 us / 198` | `8.27 us / 164` | regress |
| `weighted-warehouse-lanes-24x18` | `15.76 us / 334` | `16.08 us / 301` | slight runtime win, worse search surface |
| `weighted-comb-trap-20x10` | `5.77 us / 144` | `6.77 us / 143` | target win |

Uniform control:

- The temporary uniform-control report matched the canonical `AStar` report
  exactly on scenario id, `visited_nodes`, and `path_cost`, so the weighted-only
  gate preserved the frozen uniform search shape.
- That was still not free. The isolated `cargo bench --bench baseline astar/`
  candidate wave showed statistically significant runtime regressions on four
  of five frozen uniform scenarios: density about `+11%`, warehouse about `+7%`,
  gap-wall about `+11%`, and comb about `+12%`, with rooms showing no
  statistically significant change.

## Observations

- The packet is not useless. It does exactly what `C039` suggested on the
  comb-like slice and partially rescues the warehouse-like slice.
- The packet is still not keepable. The widened weighted standing falls from
  the kept `4/6` `AStar` lead to a `3/3` split, and four of six weighted
  scenarios regress relative to the restored pre-guidance `AStar` baseline.
- The failure mode is now narrower than it was before `C041`: the repo does
  not want a cost-first equal-`f` rule on every weighted grid. The next branch
  must be more selective than "weighted grid implies cost-first guidance."
- TFS remains unrelated to this failure and stays deferred behind a future
  continuous-foundation packet.

## Decision

- Revert the `weighted-astar-guidance-v0` implementation.
- Restore the canonical weighted `AStar` report and weighted comparison
  markdown to the pre-guidance baseline.
- Keep the failed-wave evidence in:
  - `loops/pathfinding-algorithm-bakeoff/artifacts/C041-astar-weighted-benchmark-pack-v0-candidate.json`
  - `loops/pathfinding-algorithm-bakeoff/artifacts/C041-astar-vs-dijkstra-weighted-benchmark-pack-v0-candidate.md`
  - `loops/pathfinding-algorithm-bakeoff/artifacts/C041-astar-uniform-control.json`
  - `loops/pathfinding-algorithm-bakeoff/artifacts/C041-weighted-warehouse-lanes-24x18-diagnostics.md`
  - `loops/pathfinding-algorithm-bakeoff/artifacts/C041-weighted-comb-trap-20x10-diagnostics.md`
- Reopen weighted follow-up selection with the primary question narrowed to:
  should the next branch be plateau-only tuning, a more selective conditional
  guidance rule, or a different weighted family entirely?
