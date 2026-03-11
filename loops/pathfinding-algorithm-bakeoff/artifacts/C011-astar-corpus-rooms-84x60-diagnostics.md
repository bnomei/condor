# A* Diagnostics

Pack: `scenario-pack-v0-alpha` (format `1`)
Scenario: `corpus-rooms-84x60`
Benchmark id: `astar/corpus/synthetic-rooms/corpus-rooms-84x60`
Family: `synthetic-rooms`
Slice: `corpus`
Dimensions: `84x60`
Movement model: `4-way`
Cost model: `uniform`
Benchmark reason: `Structural Tier 1 rooms-and-corridors case`
Walkable cells: `4698`
Blocked cells: `342`

## Search outcome

- Result found: `true`
- Path cost: `400`
- A* visited nodes: `4000`
- BFS visited nodes: `4698`

## Frontier diagnostics

- Frontier pushes: `5936`
- Frontier pops: `5854`
- Stale pops skipped: `1854`
- Peak frontier length: `722`
- Relaxation attempts: `15139`
- Relaxations accepted: `5935`
- Distinct popped `f` levels: `130`
- Longest same-`f` pop run: `822`
- Goal-cost plateau pops: `64`

## Derived ratios

- Stale-pop rate: `31.67%`
- Accepted-relaxation rate: `39.20%`
- Frontier pushes per visited node: `1.48`
- Peak frontier share of walkable cells: `15.37%`
- Goal-cost plateau share of visited nodes: `1.60%`
- Mean heuristic slack: `154.66`
- Zero-slack share: `1.60%`
- Slack 1-4 share: `0.55%`
- Slack 5-16 share: `1.65%`
- Slack 17+ share: `96.20%`

## Heuristic slack diagnostics

- Zero-slack pops: `64`
- Slack 1-4 pops: `22`
- Slack 5-16 pops: `66`
- Slack 17+ pops: `3848`
- Max heuristic slack: `274`
