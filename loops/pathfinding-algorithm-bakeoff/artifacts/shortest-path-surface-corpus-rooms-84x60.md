# Shortest Path Surface Topology

Pack: `scenario-pack-v0-alpha` (format `1`)
Scenario: `corpus-rooms-84x60`
Benchmark path: `corpus/synthetic-rooms/corpus-rooms-84x60`
Benchmark id: `jump-point-search/corpus/synthetic-rooms/corpus-rooms-84x60`
Family: `synthetic-rooms`
Slice: `corpus`
Dimensions: `84x60`
Movement model: `4-way`
Cost model: `uniform`
Benchmark reason: `Structural Tier 1 rooms-and-corridors case`

## Outcome

- Optimal path cost: `400`
- Walkable cells: `4698`
- Cells on some shortest path: `3622`
- Surface share of walkable cells: `77.10%`
- BFS visited nodes: `4698`
- JPS visited nodes: `4000`
- JPS visited nodes / shortest-path-surface cells: `1.10`

## Any Shortest Path Surface

- Straight corridor cells: `0`
- Branch cells: `3618`
- Elbow-turn cells: `4`
- Dead-end cells: `0`
- Branch-cell share on surface: `99.89%`
- Straight-corridor share on surface: `0.00%`

## One Concrete BFS Shortest Path

- BFS path steps: `401`
- Straight corridor steps: `0`
- Branch steps: `398`
- Elbow-turn steps: `3`
- Dead-end steps: `0`
- Branch-step share on BFS path: `99.25%`
- Straight-corridor step share on BFS path: `0.00%`
