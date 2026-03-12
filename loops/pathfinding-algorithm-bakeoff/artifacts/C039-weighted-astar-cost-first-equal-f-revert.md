# C039 Weighted A* Cost-First Equal-`f` Revert

Captured for `pathfinding-algorithm-bakeoff/C039`.

## Hypothesis

If weighted `AStar` breaks on warehouse-like stale-pop churn because equal-`f`
 tie-breaks are still too goal-directed, then preferring lower realized cost
 before lower heuristic on equal `f` should reduce the two widened-pack weighted
 loss slices without damaging the broader portfolio enough to matter.

## Validation

- `cargo bench --bench baseline`
- `cargo run --example capture_benchmark_report -- weighted dijkstra`
- `cargo run --example capture_benchmark_report -- weighted astar`
- `cargo run --example compare_benchmark_reports -- artifacts/benchmark-reports/astar-weighted-benchmark-pack-v0-alpha.json artifacts/benchmark-reports/dijkstra-weighted-benchmark-pack-v0-alpha.json artifacts/benchmark-reports/astar-vs-dijkstra-weighted-benchmark-pack-v0-alpha.md`
- `cargo run --example inspect_weighted_astar -- weighted-warehouse-lanes-24x18`
- `cargo run --example inspect_weighted_astar -- weighted-comb-trap-20x10`
- `cargo run --example inspect_weighted_astar -- weighted-ridge-bands-24x24`
- `cargo run --example capture_benchmark_report -- uniform astar /tmp/astar-uniform-c039.json`
- `cargo bench --bench baseline astar/`

## Results

Weighted candidate wave:

| Scenario | Candidate `AStar` slope (us) | `Dijkstra` slope (us) | Candidate visited nodes | `Dijkstra` visited nodes | Standing |
| --- | ---: | ---: | ---: | ---: | --- |
| `weighted-detour-7x3` | `0.85` | `0.79` | `16` | `17` | regress |
| `weighted-gap-wall-9x9` | `1.79` | `2.37` | `41` | `50` | keep win |
| `weighted-terrain-bands-12x12` | `6.43` | `5.95` | `144` | `144` | regress |
| `weighted-ridge-bands-24x24` | `9.87` | `30.95` | `198` | `513` | keep win |
| `weighted-warehouse-lanes-24x18` | `15.61` | `16.23` | `334` | `360` | flips to win |
| `weighted-comb-trap-20x10` | `6.14` | `6.35` | `144` | `152` | flips to win |

Uniform control wave:

| Scenario | Canonical `AStar` visited | Candidate visited | Candidate slope (us) |
| --- | ---: | ---: | ---: |
| `corpus-density-96` | `191` | `1653` | `288.73` |
| `corpus-rooms-84x60` | `4000` | `4520` | `268.55` |
| `corpus-warehouse-96x64` | `159` | `5304` | `392.39` |
| `corpus-gap-wall-128` | `255` | `12161` | `1091.64` |
| `stress-comb-80x48` | `80` | `80` | `6.48` |

## Observations

- The candidate is not useless. It removes warehouse stale pops entirely and
  flips both previous weighted loss slices into small wins.
- The cost is unacceptable because the ordering change is global, not
  weighted-only. Uniform `AStar` search surfaces explode on four of five frozen
  uniform scenarios, with visited-node counts growing by one order of magnitude
  on density, warehouse, and gap-wall.
- The weighted win recovery is therefore a misleading success. It comes from a
  tie-break policy that sacrifices the current uniform baseline to buy small
  weighted improvements.
- `C039` still teaches something important: a simple ordering change can rescue
  warehouse-like and comb-like weighted slices, so the next branch should stay
  in weighted `AStar` tuning, but it must be weighted-specific or otherwise
  gated so the uniform default is untouched.

## Decision

- Revert the equal-`f` cost-first ordering candidate.
- Restore the canonical weighted `AStar` artifact and comparison markdown to
  the last kept ordering.
- Keep the candidate evidence in:
  - `artifacts/benchmark-reports/astar-weighted-benchmark-pack-v0-c039.json`
  - `artifacts/benchmark-reports/astar-vs-dijkstra-weighted-benchmark-pack-v0-c039.md`
  - `loops/pathfinding-algorithm-bakeoff/artifacts/C039-astar-uniform-report.json`
  - `loops/pathfinding-algorithm-bakeoff/artifacts/C039-weighted-warehouse-lanes-24x18-diagnostics.md`
  - `loops/pathfinding-algorithm-bakeoff/artifacts/C039-weighted-comb-trap-20x10-diagnostics.md`
  - `loops/pathfinding-algorithm-bakeoff/artifacts/C039-weighted-ridge-bands-24x24-diagnostics.md`
- Point the next cycle at weighted-only `AStar` tuning selection rather than
  any more global comparator experiments.
