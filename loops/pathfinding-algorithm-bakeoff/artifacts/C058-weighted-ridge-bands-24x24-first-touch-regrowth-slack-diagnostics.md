# Weighted A* Diagnostics

Pack: `weighted-benchmark-pack-v0-alpha` (format `1`)
Scenario: `weighted-ridge-bands-24x24`
Benchmark id: `astar/corpus/weighted-ridge-bands/weighted-ridge-bands-24x24`
Family: `weighted-ridge-bands`
Slice: `corpus`
Dimensions: `24x24`
Movement model: `4-way`
Cost model: `weighted`
Benchmark reason: `Broader terrain-like weighted ridges with cheaper top and bottom detours`
Walkable cells: `576`
Blocked cells: `0`
Weighted cells: `190` (32.99%)
Mean weighted cell cost: `5.61`
Max cell cost: `7`

## Benchmark summary

- `AStar` slope: `8.23 us`
- `Dijkstra` slope: `26.07 us`
- Runtime delta (`AStar - Dijkstra`): `-17.84 us`
- `AStar` ns per visited node: `50.18`
- `Dijkstra` ns per visited node: `50.82`

## Search outcome

- `AStar` result found: `true`
- `Dijkstra` result found: `true`
- `AStar` path cost: `39`
- `Dijkstra` path cost: `39`
- `AStar` visited nodes: `164`
- `Dijkstra` visited nodes: `513`

## Path profile

- `AStar` steps / weighted steps / max step cost: `39` / `0` / `1`
- `Dijkstra` steps / weighted steps / max step cost: `39` / `0` / `1`

## A* frontier diagnostics

- Frontier pushes: `263`
- Frontier pops: `164`
- Stale pops skipped: `0`
- Peak frontier length: `100`
- Relaxation attempts: `637`
- Relaxations accepted: `262`
- Distinct popped `f` levels: `16`
- Longest same-`f` pop run: `66`
- Goal-cost plateau pops: `66`

## Goal-discovery phases

- First goal discovered after visited nodes: `163`
- First goal discovery path cost: `39`
- Frontier length at first goal discovery: `99`
- Frontier bands below / at / above first goal cost: `0` / `15` / `84`
- Visited nodes before / after goal discovery: `163` / `1`
- Stale pops before / after goal discovery: `0` / `0`
- Mean heuristic slack before / after goal discovery: `9.67` / `0.00`

## Post-goal ordering surface

- Post-goal visited nodes below / at / above first goal cost: `0` / `1` / `0`
- Post-goal stale pops below / at / above first goal cost: `0` / `0` / `0`

## Post-goal regrowth

- Relaxation attempts after goal discovery: `3`
- Accepted relaxations after goal discovery: `1`
- Accepted post-goal first-touch discoveries: `1`
- Accepted post-goal improvement churn: `0`
- Accepted post-goal relaxations per post-goal visited node: `1.00`
- Accepted post-goal regrowth ratio vs frontier-at-discovery: `0.01`
- First-touch post-goal slack zero / 1-4 / 5-16 / 17+: `1` / `0` / `0` / `0`
- First-touch post-goal mean / max slack: `0.00` / `0`

## Derived ratios

- Stale-pop rate: `0.00%`
- Stale-pop rate before / after goal discovery: `0.00%` / `0.00%`
- Phase-local stale-pop rate after goal discovery: `0.00%`
- Accepted-relaxation rate: `41.13%`
- Accepted-relaxation rate after goal discovery: `33.33%`
- Frontier pushes per visited node: `1.60`
- Peak frontier share of walkable cells: `17.36%`
- Goal-cost plateau share of visited nodes: `40.24%`
- Visited-node share before / after goal discovery: `99.39%` / `0.61%`
- Post-goal visited share below / at / above first goal cost: `0.00%` / `100.00%` / `0.00%`
- Post-goal stale share below / at / above first goal cost: `0.00%` / `0.00%` / `0.00%`
- Post-goal regrowth share first-touch / improved: `100.00%` / `0.00%`
- First-touch post-goal slack share zero / 1-4 / 5-16 / 17+: `100.00%` / `0.00%` / `0.00%` / `0.00%`
- Mean heuristic slack: `9.62`
- Zero-slack share: `17.68%`
- Slack 1-4 share: `10.98%`
- Slack 5-16 share: `60.98%`
- Slack 17+ share: `10.37%`

## Heuristic slack diagnostics

- Zero-slack pops: `29`
- Slack 1-4 pops: `18`
- Slack 5-16 pops: `100`
- Slack 17+ pops: `17`
- Max heuristic slack: `22`

## Map overlay

Legend: `S` start, `G` goal, `#` blocked, `.` cost-1 open cell, digits mark weighted cells, `*` shared path cells, `a` A*-only path cells, `d` Dijkstra-only path cells.

```text
........................
........................
..........77777.........
..........77777.........
....4444..77777.........
....4444..77777.........
....4444..77777...555...
....4444..77777...555...
....4444..77777...555...
....4444..77777...555...
....4444..77777...555...
....4444..77777...555...
S***4444..77777...555**G
...*4444..77777...555*..
...*4444..77777...555*..
...*4444..77777...555*..
...*4444..77777...555*..
...*4444..77777...555*..
...*4444..77777*******..
...*4444..77777*........
...*************........
........................
........................
........................
```
