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
- JPS visited nodes: `254`
- BFS visited nodes: `16255`
- A* visited nodes: `255`
- RSR visited nodes: `569`

## Scan diagnostics

- Frontier pushes: `568`
- Frontier pops: `254`
- Stale pops skipped: `0`
- Peak frontier length: `315`
- Scan attempts: `1012`
- Successful scans: `821`
- Blocked scans: `191`
- Relaxation attempts: `821`
- Relaxations accepted: `567`
- Total jump length: `823`
- Max jump length: `2`
- One-step stops: `819`
- Jump length 2-4 stops: `2`
- Jump length 5+ stops: `0`
- Goal stops: `1`
- Branch stops: `817`
- Elbow-turn stops: `3`
- Dead-end stops: `0`

## Derived ratios

- Successful-scan rate: `81.13%`
- Blocked-scan rate: `18.87%`
- Accepted-relaxation rate: `69.06%`
- Mean jump length on successful scans: `1.00`
- One-step stop share: `99.76%`
- Branch-stop share: `99.51%`
- Elbow-stop share: `0.37%`
- Dead-end-stop share: `0.00%`
- Goal-stop share: `0.12%`
- Frontier pushes per visited node: `2.24`
- Peak frontier share of walkable cells: `1.94%`

## Grid topology

- Walkable cells: `16257`
- Blocked cells: `127`
- Straight corridor cells: `1`
- Branch cells: `16248`
- Elbow-turn cells: `8`
- Dead-end cells: `0`
- Straight-corridor share of walkable cells: `0.01%`
- Branch-cell share of walkable cells: `99.94%`
