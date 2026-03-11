# Jump Point Search Diagnostics

Pack: `scenario-pack-v0-alpha` (format `1`)
Scenario: `corpus-warehouse-96x64`
Benchmark id: `jump-point-search/corpus/structured-warehouse/corpus-warehouse-96x64`
Family: `structured-warehouse`
Slice: `corpus`
Dimensions: `96x64`
Movement model: `4-way`
Cost model: `uniform`
Benchmark reason: `Tier 2 structured synthetic warehouse case`

## Search outcome

- Result found: `true`
- Path cost: `158`
- JPS visited nodes: `144`
- BFS visited nodes: `5304`
- A* visited nodes: `159`
- RSR visited nodes: `2311`

## Scan diagnostics

- Frontier pushes: `285`
- Frontier pops: `144`
- Stale pops skipped: `0`
- Peak frontier length: `142`
- Scan attempts: `572`
- Successful scans: `427`
- Blocked scans: `145`
- Relaxation attempts: `427`
- Relaxations accepted: `284`
- Total jump length: `457`
- Max jump length: `2`
- One-step stops: `397`
- Jump length 2-4 stops: `30`
- Jump length 5+ stops: `0`
- Goal stops: `1`
- Branch stops: `423`
- Elbow-turn stops: `3`
- Dead-end stops: `0`

## Derived ratios

- Successful-scan rate: `74.65%`
- Blocked-scan rate: `25.35%`
- Accepted-relaxation rate: `66.51%`
- Mean jump length on successful scans: `1.07`
- One-step stop share: `92.97%`
- Branch-stop share: `99.06%`
- Elbow-stop share: `0.70%`
- Dead-end-stop share: `0.00%`
- Goal-stop share: `0.23%`
- Frontier pushes per visited node: `1.98`
- Peak frontier share of walkable cells: `2.68%`

## Grid topology

- Walkable cells: `5304`
- Blocked cells: `840`
- Straight corridor cells: `120`
- Branch cells: `5180`
- Elbow-turn cells: `4`
- Dead-end cells: `0`
- Straight-corridor share of walkable cells: `2.26%`
- Branch-cell share of walkable cells: `97.66%`
