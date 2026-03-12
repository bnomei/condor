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

- Weighted guidance enabled: `true`
- `AStar` slope: `5.77 us`
- `Dijkstra` slope: `5.73 us`
- Runtime delta (`AStar - Dijkstra`): `+0.04 us`
- `AStar` ns per visited node: `40.08`
- `Dijkstra` ns per visited node: `37.73`

## Search outcome

- `AStar` result found: `true`
- `Dijkstra` result found: `true`
- `AStar` path cost: `37`
- `Dijkstra` path cost: `37`
- `AStar` visited nodes: `144`
- `Dijkstra` visited nodes: `152`

## Path profile

- `AStar` steps / weighted steps / max step cost: `37` / `0` / `1`
- `Dijkstra` steps / weighted steps / max step cost: `37` / `0` / `1`

## A* frontier diagnostics

- Frontier pushes: `156`
- Frontier pops: `144`
- Stale pops skipped: `0`
- Peak frontier length: `14`
- Relaxation attempts: `444`
- Relaxations accepted: `155`
- Distinct popped `f` levels: `11`
- Longest same-`f` pop run: `125`
- Goal-cost plateau pops: `125`

## Derived ratios

- Stale-pop rate: `0.00%`
- Accepted-relaxation rate: `34.91%`
- Frontier pushes per visited node: `1.08`
- Peak frontier share of walkable cells: `8.75%`
- Goal-cost plateau share of visited nodes: `86.81%`
- Mean heuristic slack: `7.38`
- Zero-slack share: `20.14%`
- Slack 1-4 share: `19.44%`
- Slack 5-16 share: `58.33%`
- Slack 17+ share: `2.08%`

## Heuristic slack diagnostics

- Zero-slack pops: `29`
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
