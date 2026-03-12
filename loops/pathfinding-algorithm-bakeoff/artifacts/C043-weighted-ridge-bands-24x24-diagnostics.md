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

- `AStar` slope: `9.52 us`
- `Dijkstra` slope: `26.07 us`
- Runtime delta (`AStar - Dijkstra`): `-16.55 us`
- `AStar` ns per visited node: `58.04`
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
- Plateau-run guidance enabled: `false`
- Plateau-run guidance trigger `f`: `n/a`
- Plateau-run guidance trigger same-`f` run: `n/a`
- Plateau-run guidance trigger stale pops: `n/a`

## Derived ratios

- Stale-pop rate: `0.00%`
- Accepted-relaxation rate: `41.13%`
- Frontier pushes per visited node: `1.60`
- Peak frontier share of walkable cells: `17.36%`
- Goal-cost plateau share of visited nodes: `40.24%`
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
