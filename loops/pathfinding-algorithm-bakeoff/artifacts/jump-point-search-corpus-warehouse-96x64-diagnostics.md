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
- JPS visited nodes: `18`
- BFS visited nodes: `5304`
- A* visited nodes: `159`
- RSR visited nodes: `2311`

## Scan diagnostics

- Frontier pushes: `49`
- Frontier pops: `18`
- Stale pops skipped: `0`
- Peak frontier length: `32`
- Scan attempts: `68`
- Successful scans: `49`
- Blocked scans: `19`
- Relaxation attempts: `49`
- Relaxations accepted: `48`
- Total jump length: `303`
- Max jump length: `63`
- One-step stops: `0`
- Jump length 2-4 stops: `31`
- Jump length 5+ stops: `18`
- Goal stops: `1`
- Forced-turn stops: `46`
- Goal-axis-alignment stops: `1`
- Elbow-turn stops: `1`
- Dead-end stops: `0`

## Derived ratios

- Successful-scan rate: `72.06%`
- Blocked-scan rate: `27.94%`
- Accepted-relaxation rate: `97.96%`
- Mean jump length on successful scans: `6.18`
- One-step stop share: `0.00%`
- Forced-turn stop share: `93.88%`
- Goal-axis-alignment stop share: `2.04%`
- Elbow-stop share: `2.04%`
- Dead-end-stop share: `0.00%`
- Goal-stop share: `2.04%`
- Frontier pushes per visited node: `2.72`
- Peak frontier share of walkable cells: `0.60%`

## Grid topology

- Walkable cells: `5304`
- Blocked cells: `840`
- Straight corridor cells: `120`
- Branch cells: `5180`
- Elbow-turn cells: `4`
- Dead-end cells: `0`
- Straight-corridor share of walkable cells: `2.26%`
- Branch-cell share of walkable cells: `97.66%`
