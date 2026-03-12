# Weighted A* Diagnostics

Pack: `weighted-benchmark-pack-v0-alpha` (format `1`)
Scenario: `weighted-warehouse-lanes-24x18`
Benchmark id: `astar/corpus/weighted-warehouse-lanes/weighted-warehouse-lanes-24x18`
Family: `weighted-warehouse-lanes`
Slice: `corpus`
Dimensions: `24x18`
Movement model: `4-way`
Cost model: `weighted`
Benchmark reason: `Structured warehouse cross-aisle toll that rewards a longer cheaper lane switch`
Walkable cells: `362`
Blocked cells: `70`
Weighted cells: `24` (6.63%)
Mean weighted cell cost: `9.00`
Max cell cost: `9`

## Benchmark summary

- `AStar` slope: `16.20 us`
- `Dijkstra` slope: `15.14 us`
- Runtime delta (`AStar - Dijkstra`): `+1.06 us`
- `AStar` ns per visited node: `53.81`
- `Dijkstra` ns per visited node: `42.05`

## Search outcome

- `AStar` result found: `true`
- `Dijkstra` result found: `true`
- `AStar` path cost: `43`
- `Dijkstra` path cost: `43`
- `AStar` visited nodes: `301`
- `Dijkstra` visited nodes: `360`

## Path profile

- `AStar` steps / weighted steps / max step cost: `35` / `1` / `9`
- `Dijkstra` steps / weighted steps / max step cost: `35` / `1` / `9`

## A* frontier diagnostics

- Frontier pushes: `399`
- Frontier pops: `366`
- Stale pops skipped: `65`
- Peak frontier length: `103`
- Relaxation attempts: `998`
- Relaxations accepted: `398`
- Distinct popped `f` levels: `11`
- Longest same-`f` pop run: `198`
- Goal-cost plateau pops: `1`

## Goal-discovery phases

- First goal discovered after visited nodes: `70`
- First goal discovery path cost: `43`
- Frontier length at first goal discovery: `26`
- Frontier bands below / at / above first goal cost: `25` / `1` / `0`
- Visited nodes before / after goal discovery: `70` / `231`
- Stale pops before / after goal discovery: `0` / `65`
- Mean heuristic slack before / after goal discovery: `12.11` / `11.17`

## Post-goal ordering surface

- Post-goal visited nodes below / at / above first goal cost: `230` / `1` / `0`
- Post-goal stale pops below / at / above first goal cost: `65` / `0` / `0`

## Post-goal regrowth

- Relaxation attempts after goal discovery: `773`
- Accepted relaxations after goal discovery: `303`
- Accepted post-goal first-touch discoveries: `238`
- Accepted post-goal improvement churn: `65`
- Accepted post-goal relaxations per post-goal visited node: `1.31`
- Accepted post-goal regrowth ratio vs frontier-at-discovery: `11.65`
- First-touch post-goal slack zero / 1-4 / 5-16 / 17+: `0` / `0` / `202` / `36`
- First-touch post-goal mean / max slack: `11.54` / `20`

## Derived ratios

- Stale-pop rate: `17.76%`
- Stale-pop rate before / after goal discovery: `0.00%` / `17.76%`
- Phase-local stale-pop rate after goal discovery: `21.96%`
- Accepted-relaxation rate: `39.88%`
- Accepted-relaxation rate after goal discovery: `39.20%`
- Frontier pushes per visited node: `1.33`
- Peak frontier share of walkable cells: `28.45%`
- Goal-cost plateau share of visited nodes: `0.33%`
- Visited-node share before / after goal discovery: `23.26%` / `76.74%`
- Post-goal visited share below / at / above first goal cost: `99.57%` / `0.43%` / `0.00%`
- Post-goal stale share below / at / above first goal cost: `100.00%` / `0.00%` / `0.00%`
- Post-goal regrowth share first-touch / improved: `78.55%` / `21.45%`
- First-touch post-goal slack share zero / 1-4 / 5-16 / 17+: `0.00%` / `0.00%` / `84.87%` / `15.13%`
- Mean heuristic slack: `11.39`
- Zero-slack share: `0.33%`
- Slack 1-4 share: `0.00%`
- Slack 5-16 share: `87.38%`
- Slack 17+ share: `12.29%`

## Heuristic slack diagnostics

- Zero-slack pops: `1`
- Slack 1-4 pops: `0`
- Slack 5-16 pops: `263`
- Slack 17+ pops: `37`
- Max heuristic slack: `28`

## Map overlay

Legend: `S` start, `G` goal, `#` blocked, `.` cost-1 open cell, digits mark weighted cells, `*` shared path cells, `a` A*-only path cells, `d` Dijkstra-only path cells.

```text
ddd*********************
d..a#...#...#...#...#..*
d..a#...#...#...#...#..*
d..a#...#...#...#...#..*
d..a#...#...#...#...#..*
*aaa#...#...#...#...#..*
S9999999999999999999999G
....#...#...#...#...#...
....#...#...#...#...#...
....#...#...#...#...#...
....#...#...#...#...#...
....#...#...#...#...#...
........................
....#...#...#...#...#...
....#...#...#...#...#...
....#...#...#...#...#...
....#...#...#...#...#...
........................
```
