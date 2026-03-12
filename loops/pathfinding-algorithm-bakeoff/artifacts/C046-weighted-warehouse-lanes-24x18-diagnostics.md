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
- `AStar` visited nodes: `300`
- `Dijkstra` visited nodes: `360`

## Path profile

- `AStar` steps / weighted steps / max step cost: `35` / `1` / `9`
- `Dijkstra` steps / weighted steps / max step cost: `35` / `1` / `9`

## A* frontier diagnostics

- Frontier pushes: `366`
- Frontier pops: `366`
- Stale pops skipped: `65`
- Peak frontier length: `89`
- Relaxation attempts: `998`
- Relaxations accepted: `365`
- Distinct popped `f` levels: `10`
- Longest same-`f` pop run: `198`
- Goal-cost plateau pops: `0`

## Goal-discovery phases

- First goal discovered after visited nodes: `70`
- First goal discovery path cost: `43`
- Frontier length at first goal discovery: `26`
- Visited nodes before / after goal discovery: `70` / `230`
- Stale pops before / after goal discovery: `0` / `65`
- Mean heuristic slack before / after goal discovery: `12.11` / `11.22`

## Incumbent bound

- Weighted mode detected: `true`
- Incumbent goal-cost bound: `43`
- Incumbent-pruned relaxations: `48`
- Incumbent cutoff triggered: `true`
- Incumbent cutoff estimated total cost: `43`

## Derived ratios

- Stale-pop rate: `17.76%`
- Stale-pop rate before / after goal discovery: `0.00%` / `17.76%`
- Accepted-relaxation rate: `36.57%`
- Incumbent-pruned relaxation rate: `4.81%`
- Frontier pushes per visited node: `1.22`
- Peak frontier share of walkable cells: `24.59%`
- Goal-cost plateau share of visited nodes: `0.00%`
- Visited-node share before / after goal discovery: `23.33%` / `76.67%`
- Mean heuristic slack: `11.43`
- Zero-slack share: `0.00%`
- Slack 1-4 share: `0.00%`
- Slack 5-16 share: `87.67%`
- Slack 17+ share: `12.33%`

## Heuristic slack diagnostics

- Zero-slack pops: `0`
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
