# C038 Weighted A* Loss Diagnostics Keep

Captured for `pathfinding-algorithm-bakeoff/C038`.

## Hypothesis

If the two widened-pack weighted `AStar` losses are inspected at the scenario
level, then the repo should be able to classify whether they reflect one shared
weighted-search failure mode or two distinct failure modes before selecting the
next weighted packet.

## Validation

- `cargo run --example inspect_weighted_astar -- weighted-warehouse-lanes-24x18`
- `cargo run --example inspect_weighted_astar -- weighted-comb-trap-20x10`
- `cargo run --example inspect_weighted_astar -- weighted-ridge-bands-24x24`

## Results

Targeted weighted diagnostics:

| Scenario | Runtime standing | `AStar` visited | `Dijkstra` visited | Stale-pop rate | Mean slack | Goal-cost plateau share | Longest same-`f` run |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `weighted-warehouse-lanes-24x18` | `AStar` slower (`16.46 us` vs `15.44 us`) | `301` | `360` | `17.76%` | `11.39` | `0.33%` | `198` |
| `weighted-comb-trap-20x10` | `AStar` slower (`6.74 us` vs `6.01 us`) | `143` | `152` | `0.00%` | `7.43` | `86.71%` | `124` |
| `weighted-ridge-bands-24x24` | control win (`8.60 us` vs `26.78 us`) | `164` | `513` | `0.00%` | `9.62` | `40.24%` | `66` |

Shared path-cost parity stayed intact on all inspected scenarios, and the
loss-slice path profiles matched `Dijkstra` exactly:

- `weighted-warehouse-lanes-24x18`: both algorithms found cost `43`, crossed
  exactly one cost-`9` toll cell, and used a `35`-step path.
- `weighted-comb-trap-20x10`: both algorithms found cost `37`, avoided all
  weighted cells, and used a `37`-step detour path.

## Observations

- The two weighted losses are not the same failure mode.
- `weighted-warehouse-lanes-24x18` is a weak-heuristic plus stale-frontier
  churn case: only `6.63%` of cells are weighted, but they form a decisive toll
  row, and `AStar` spends almost all pops in slack bands `5..=28` while also
  skipping `65` stale pops. The heuristic is admissible, but it does not price
  the lane-switch decision strongly enough to keep the frontier tight.
- `weighted-comb-trap-20x10` is a same-`f` plateau case, not a stale-pop case:
  stale pops are `0`, but `86.71%` of visited nodes lie on the goal-cost
  plateau and the longest equal-`f` run reaches `124` pops. Once the cheap
  bottom detour is discovered, the Manhattan heuristic provides too little
  discrimination to avoid near-plateau behavior.
- The control win on `weighted-ridge-bands-24x24` shows that weighted slack by
  itself is not fatal. `AStar` still wins decisively when the geometry offers a
  broad directional bias instead of a single toll row or a long plateau.

## Decision

- Keep the new weighted-scenario inspector in
  `examples/inspect_weighted_astar.rs`.
- Keep `AStar` as the weighted portfolio leader on the widened pack.
- Do not emit another weighted algorithm family packet yet.
- Point the next cycle at weighted `AStar` tuning selection, with the repo now
  knowing that warehouse-like losses are heuristic-slack plus stale-pop cases
  while comb-like losses are equal-`f` plateau cases.
