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

- `AStar` slope: `9.87 us`
- `Dijkstra` slope: `30.95 us`
- Runtime delta (`AStar - Dijkstra`): `-21.07 us`
- `AStar` ns per visited node: `49.87`
- `Dijkstra` ns per visited node: `60.32`

## Search outcome

- `AStar` result found: `true`
- `Dijkstra` result found: `true`
- `AStar` path cost: `39`
- `Dijkstra` path cost: `39`
- `AStar` visited nodes: `198`
- `Dijkstra` visited nodes: `513`

## Path profile

- `AStar` steps / weighted steps / max step cost: `39` / `0` / `1`
- `Dijkstra` steps / weighted steps / max step cost: `39` / `0` / `1`

## A* frontier diagnostics

- Frontier pushes: `284`
- Frontier pops: `198`
- Stale pops skipped: `0`
- Peak frontier length: `88`
- Relaxation attempts: `763`
- Relaxations accepted: `283`
- Distinct popped `f` levels: `16`
- Longest same-`f` pop run: `100`
- Goal-cost plateau pops: `100`

## Derived ratios

- Stale-pop rate: `0.00%`
- Accepted-relaxation rate: `37.09%`
- Frontier pushes per visited node: `1.43`
- Peak frontier share of walkable cells: `15.28%`
- Goal-cost plateau share of visited nodes: `50.51%`
- Mean heuristic slack: `8.06`
- Zero-slack share: `30.30%`
- Slack 1-4 share: `9.09%`
- Slack 5-16 share: `52.02%`
- Slack 17+ share: `8.59%`

## Heuristic slack diagnostics

- Zero-slack pops: `60`
- Slack 1-4 pops: `18`
- Slack 5-16 pops: `103`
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
