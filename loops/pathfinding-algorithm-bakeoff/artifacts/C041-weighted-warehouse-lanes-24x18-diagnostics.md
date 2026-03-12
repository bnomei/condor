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

- Weighted guidance enabled: `true`
- `AStar` slope: `15.76 us`
- `Dijkstra` slope: `15.31 us`
- Runtime delta (`AStar - Dijkstra`): `+0.45 us`
- `AStar` ns per visited node: `47.19`
- `Dijkstra` ns per visited node: `42.53`

## Search outcome

- `AStar` result found: `true`
- `Dijkstra` result found: `true`
- `AStar` path cost: `43`
- `Dijkstra` path cost: `43`
- `AStar` visited nodes: `334`
- `Dijkstra` visited nodes: `360`

## Path profile

- `AStar` steps / weighted steps / max step cost: `35` / `1` / `9`
- `Dijkstra` steps / weighted steps / max step cost: `35` / `1` / `9`

## A* frontier diagnostics

- Frontier pushes: `357`
- Frontier pops: `334`
- Stale pops skipped: `0`
- Peak frontier length: `39`
- Relaxation attempts: `1118`
- Relaxations accepted: `356`
- Distinct popped `f` levels: `11`
- Longest same-`f` pop run: `198`
- Goal-cost plateau pops: `34`

## Derived ratios

- Stale-pop rate: `0.00%`
- Accepted-relaxation rate: `31.84%`
- Frontier pushes per visited node: `1.07`
- Peak frontier share of walkable cells: `10.77%`
- Goal-cost plateau share of visited nodes: `10.18%`
- Mean heuristic slack: `11.49`
- Zero-slack share: `0.30%`
- Slack 1-4 share: `0.00%`
- Slack 5-16 share: `85.03%`
- Slack 17+ share: `14.67%`

## Heuristic slack diagnostics

- Zero-slack pops: `1`
- Slack 1-4 pops: `0`
- Slack 5-16 pops: `284`
- Slack 17+ pops: `49`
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
