# Jump Point Search Diagnostics

Pack: `scenario-pack-v0-alpha` (format `1`)
Scenario: `corpus-gap-wall-128`
Benchmark id: `jump-point-search/corpus/synthetic-chokepoint/corpus-gap-wall-128`
Family: `synthetic-chokepoint`
Slice: `corpus`
Dimensions: `128x128`
Movement model: `4-way`
Cost model: `uniform`
Benchmark reason: `Preserve the existing bootstrap choke-point benchmark`

## Search outcome

- Result found: `true`
- Path cost: `254`
- JPS visited nodes: `8`
- BFS visited nodes: `16255`
- A* visited nodes: `255`
- RSR visited nodes: `569`

## Scan diagnostics

- Frontier pushes: `12`
- Frontier pops: `8`
- Stale pops skipped: `0`
- Peak frontier length: `5`
- Scan attempts: `28`
- Successful scans: `18`
- Blocked scans: `10`
- Relaxation attempts: `18`
- Relaxations accepted: `11`
- Total jump length: `1142`
- Max jump length: `127`
- One-step stops: `0`
- Jump length 2-4 stops: `2`
- Jump length 5+ stops: `16`
- Goal stops: `1`
- Forced-turn stops: `5`
- Goal-axis-alignment stops: `4`
- Elbow-turn stops: `8`
- Dead-end stops: `0`

## Derived ratios

- Successful-scan rate: `64.29%`
- Blocked-scan rate: `35.71%`
- Accepted-relaxation rate: `61.11%`
- Mean jump length on successful scans: `63.44`
- One-step stop share: `0.00%`
- Forced-turn stop share: `27.78%`
- Goal-axis-alignment stop share: `22.22%`
- Elbow-stop share: `44.44%`
- Dead-end-stop share: `0.00%`
- Goal-stop share: `5.56%`
- Frontier pushes per visited node: `1.50`
- Peak frontier share of walkable cells: `0.03%`

## Grid topology

- Walkable cells: `16257`
- Blocked cells: `127`
- Straight corridor cells: `1`
- Branch cells: `16248`
- Elbow-turn cells: `8`
- Dead-end cells: `0`
- Straight-corridor share of walkable cells: `0.01%`
- Branch-cell share of walkable cells: `99.94%`
