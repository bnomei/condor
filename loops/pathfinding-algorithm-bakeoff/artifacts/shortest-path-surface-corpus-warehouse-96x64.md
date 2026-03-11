# Shortest Path Surface Topology

Pack: `scenario-pack-v0-alpha` (format `1`)
Scenario: `corpus-warehouse-96x64`
Benchmark path: `corpus/structured-warehouse/corpus-warehouse-96x64`
Benchmark id: `jump-point-search/corpus/structured-warehouse/corpus-warehouse-96x64`
Family: `structured-warehouse`
Slice: `corpus`
Dimensions: `96x64`
Movement model: `4-way`
Cost model: `uniform`
Benchmark reason: `Tier 2 structured synthetic warehouse case`

## Outcome

- Optimal path cost: `158`
- Walkable cells: `5304`
- Cells on some shortest path: `5304`
- Surface share of walkable cells: `100.00%`
- BFS visited nodes: `5304`
- JPS visited nodes: `144`
- JPS visited nodes / shortest-path-surface cells: `0.03`

## Any Shortest Path Surface

- Straight corridor cells: `120`
- Branch cells: `5180`
- Elbow-turn cells: `4`
- Dead-end cells: `0`
- Branch-cell share on surface: `97.66%`
- Straight-corridor share on surface: `2.26%`

## One Concrete BFS Shortest Path

- BFS path steps: `159`
- Straight corridor steps: `15`
- Branch steps: `141`
- Elbow-turn steps: `3`
- Dead-end steps: `0`
- Branch-step share on BFS path: `88.68%`
- Straight-corridor step share on BFS path: `9.43%`
