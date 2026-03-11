# A* Diagnostics

Pack: `scenario-pack-v0-alpha` (format `1`)
Scenario: `corpus-warehouse-96x64`
Benchmark id: `astar/corpus/structured-warehouse/corpus-warehouse-96x64`
Family: `structured-warehouse`
Slice: `corpus`
Dimensions: `96x64`
Movement model: `4-way`
Cost model: `uniform`
Benchmark reason: `Tier 2 structured synthetic warehouse case`
Walkable cells: `5304`
Blocked cells: `840`

## Search outcome

- Result found: `true`
- Path cost: `158`
- A* visited nodes: `159`
- BFS visited nodes: `5304`

## Frontier diagnostics

- Frontier pushes: `300`
- Frontier pops: `159`
- Stale pops skipped: `0`
- Peak frontier length: `142`
- Relaxation attempts: `457`
- Relaxations accepted: `299`
- Distinct popped `f` levels: `1`
- Longest same-`f` pop run: `159`
- Goal-cost plateau pops: `159`

## Derived ratios

- Stale-pop rate: `0.00%`
- Accepted-relaxation rate: `65.43%`
- Frontier pushes per visited node: `1.89`
- Peak frontier share of walkable cells: `2.68%`
- Goal-cost plateau share of visited nodes: `100.00%`
- Mean heuristic slack: `0.00`
- Zero-slack share: `100.00%`
- Slack 1-4 share: `0.00%`
- Slack 5-16 share: `0.00%`
- Slack 17+ share: `0.00%`

## Heuristic slack diagnostics

- Zero-slack pops: `159`
- Slack 1-4 pops: `0`
- Slack 5-16 pops: `0`
- Slack 17+ pops: `0`
- Max heuristic slack: `0`
