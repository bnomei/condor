# Jump Point Search Diagnostics

Pack: `scenario-pack-v0-alpha` (format `1`)
Scenario: `corpus-rooms-84x60`
Benchmark id: `jump-point-search/corpus/synthetic-rooms/corpus-rooms-84x60`
Family: `synthetic-rooms`
Slice: `corpus`
Dimensions: `84x60`
Movement model: `4-way`
Cost model: `uniform`
Benchmark reason: `Structural Tier 1 rooms-and-corridors case`

## Search outcome

- Result found: `true`
- Path cost: `400`
- JPS visited nodes: `4000`
- BFS visited nodes: `4698`
- A* visited nodes: `4000`
- RSR visited nodes: `934`

## Scan diagnostics

- Frontier pushes: `5936`
- Frontier pops: `5854`
- Stale pops skipped: `1854`
- Peak frontier length: `722`
- Scan attempts: `15996`
- Successful scans: `15139`
- Blocked scans: `857`
- Relaxation attempts: `15139`
- Relaxations accepted: `5935`
- Total jump length: `15139`
- Max jump length: `1`
- One-step stops: `15139`
- Jump length 2-4 stops: `0`
- Jump length 5+ stops: `0`
- Goal stops: `1`
- Branch stops: `15094`
- Elbow-turn stops: `44`
- Dead-end stops: `0`

## Derived ratios

- Successful-scan rate: `94.64%`
- Blocked-scan rate: `5.36%`
- Accepted-relaxation rate: `39.20%`
- Mean jump length on successful scans: `1.00`
- One-step stop share: `100.00%`
- Branch-stop share: `99.70%`
- Elbow-stop share: `0.29%`
- Dead-end-stop share: `0.00%`
- Goal-stop share: `0.01%`
- Frontier pushes per visited node: `1.48`
- Peak frontier share of walkable cells: `15.37%`

## Grid topology

- Walkable cells: `4698`
- Blocked cells: `342`
- Straight corridor cells: `0`
- Branch cells: `4670`
- Elbow-turn cells: `28`
- Dead-end cells: `0`
- Straight-corridor share of walkable cells: `0.00%`
- Branch-cell share of walkable cells: `99.40%`
