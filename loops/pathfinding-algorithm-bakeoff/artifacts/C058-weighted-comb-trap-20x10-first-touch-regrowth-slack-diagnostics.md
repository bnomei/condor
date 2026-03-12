# Weighted A* Diagnostics

Pack: `weighted-benchmark-pack-v0-alpha` (format `1`)
Scenario: `weighted-comb-trap-20x10`
Benchmark id: `astar/stress/weighted-heuristic-traps/weighted-comb-trap-20x10`
Family: `weighted-heuristic-traps`
Slice: `stress`
Dimensions: `20x10`
Movement model: `4-way`
Cost model: `weighted`
Benchmark reason: `Adversarial comb with an expensive direct spine and a cheaper long detour`
Walkable cells: `160`
Blocked cells: `40`
Weighted cells: `18` (11.25%)
Mean weighted cell cost: `8.00`
Max cell cost: `8`

## Benchmark summary

- `AStar` slope: `7.04 us`
- `Dijkstra` slope: `5.82 us`
- Runtime delta (`AStar - Dijkstra`): `+1.22 us`
- `AStar` ns per visited node: `49.24`
- `Dijkstra` ns per visited node: `38.27`

## Search outcome

- `AStar` result found: `true`
- `Dijkstra` result found: `true`
- `AStar` path cost: `37`
- `Dijkstra` path cost: `37`
- `AStar` visited nodes: `143`
- `Dijkstra` visited nodes: `152`

## Path profile

- `AStar` steps / weighted steps / max step cost: `37` / `0` / `1`
- `Dijkstra` steps / weighted steps / max step cost: `37` / `0` / `1`

## A* frontier diagnostics

- Frontier pushes: `188`
- Frontier pops: `143`
- Stale pops skipped: `0`
- Peak frontier length: `46`
- Relaxation attempts: `442`
- Relaxations accepted: `187`
- Distinct popped `f` levels: `11`
- Longest same-`f` pop run: `124`
- Goal-cost plateau pops: `124`

## Goal-discovery phases

- First goal discovered after visited nodes: `142`
- First goal discovery path cost: `37`
- Frontier length at first goal discovery: `46`
- Frontier bands below / at / above first goal cost: `0` / `2` / `44`
- Visited nodes before / after goal discovery: `142` / `1`
- Stale pops before / after goal discovery: `0` / `0`
- Mean heuristic slack before / after goal discovery: `7.49` / `0.00`

## Post-goal ordering surface

- Post-goal visited nodes below / at / above first goal cost: `0` / `1` / `0`
- Post-goal stale pops below / at / above first goal cost: `0` / `0` / `0`

## Post-goal regrowth

- Relaxation attempts after goal discovery: `1`
- Accepted relaxations after goal discovery: `0`
- Accepted post-goal first-touch discoveries: `0`
- Accepted post-goal improvement churn: `0`
- Accepted post-goal relaxations per post-goal visited node: `0.00`
- Accepted post-goal regrowth ratio vs frontier-at-discovery: `0.00`
- First-touch post-goal slack zero / 1-4 / 5-16 / 17+: `0` / `0` / `0` / `0`
- First-touch post-goal mean / max slack: `0.00` / `0`

## Derived ratios

- Stale-pop rate: `0.00%`
- Stale-pop rate before / after goal discovery: `0.00%` / `0.00%`
- Phase-local stale-pop rate after goal discovery: `0.00%`
- Accepted-relaxation rate: `42.31%`
- Accepted-relaxation rate after goal discovery: `0.00%`
- Frontier pushes per visited node: `1.31`
- Peak frontier share of walkable cells: `28.75%`
- Goal-cost plateau share of visited nodes: `86.71%`
- Visited-node share before / after goal discovery: `99.30%` / `0.70%`
- Post-goal visited share below / at / above first goal cost: `0.00%` / `100.00%` / `0.00%`
- Post-goal stale share below / at / above first goal cost: `0.00%` / `0.00%` / `0.00%`
- Post-goal regrowth share first-touch / improved: `0.00%` / `0.00%`
- First-touch post-goal slack share zero / 1-4 / 5-16 / 17+: `0.00%` / `0.00%` / `0.00%` / `0.00%`
- Mean heuristic slack: `7.43`
- Zero-slack share: `19.58%`
- Slack 1-4 share: `19.58%`
- Slack 5-16 share: `58.74%`
- Slack 17+ share: `2.10%`

## Heuristic slack diagnostics

- Zero-slack pops: `28`
- Slack 1-4 pops: `28`
- Slack 5-16 pops: `84`
- Slack 17+ pops: `3`
- Max heuristic slack: `25`

## Map overlay

Legend: `S` start, `G` goal, `#` blocked, `.` cost-1 open cell, digits mark weighted cells, `*` shared path cells, `a` A*-only path cells, `d` Dijkstra-only path cells.

```text
S888888888888888888G
**#...#...#...#...#*
.*#...#...#...#...#*
.*#...#...#...#...#*
.*#...#...#...#...#*
.*#...#...#...#...#*
.*#...#...#...#...#*
.*#...#...#...#...#*
.*#...#...#...#...#*
.*******************
```
