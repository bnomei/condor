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
- `AStar` visited nodes: `163`
- `Dijkstra` visited nodes: `513`

## Path profile

- `AStar` steps / weighted steps / max step cost: `39` / `0` / `1`
- `Dijkstra` steps / weighted steps / max step cost: `39` / `0` / `1`

## A* frontier diagnostics

- Frontier pushes: `262`
- Frontier pops: `164`
- Stale pops skipped: `0`
- Peak frontier length: `99`
- Relaxation attempts: `637`
- Relaxations accepted: `261`
- Distinct popped `f` levels: `16`
- Longest same-`f` pop run: `65`
- Goal-cost plateau pops: `65`

## Goal-discovery phases

- First goal discovered after visited nodes: `163`
- First goal discovery path cost: `39`
- Frontier length at first goal discovery: `99`
- Visited nodes before / after goal discovery: `163` / `0`
- Stale pops before / after goal discovery: `0` / `0`
- Mean heuristic slack before / after goal discovery: `9.67` / `0.00`

## Incumbent bound

- Weighted mode detected: `true`
- Incumbent goal-cost bound: `39`
- Incumbent-pruned relaxations: `1`
- Incumbent cutoff triggered: `true`
- Incumbent cutoff estimated total cost: `39`

## Derived ratios

- Stale-pop rate: `0.00%`
- Stale-pop rate before / after goal discovery: `0.00%` / `0.00%`
- Accepted-relaxation rate: `40.97%`
- Incumbent-pruned relaxation rate: `0.16%`
- Frontier pushes per visited node: `1.61`
- Peak frontier share of walkable cells: `17.19%`
- Goal-cost plateau share of visited nodes: `39.88%`
- Visited-node share before / after goal discovery: `100.00%` / `0.00%`
- Mean heuristic slack: `9.67`
- Zero-slack share: `17.18%`
- Slack 1-4 share: `11.04%`
- Slack 5-16 share: `61.35%`
- Slack 17+ share: `10.43%`

## Heuristic slack diagnostics

- Zero-slack pops: `28`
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
