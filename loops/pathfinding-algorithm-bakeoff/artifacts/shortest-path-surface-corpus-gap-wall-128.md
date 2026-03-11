# Shortest Path Surface Topology

Pack: `scenario-pack-v0-alpha` (format `1`)
Scenario: `corpus-gap-wall-128`
Benchmark path: `corpus/synthetic-chokepoint/corpus-gap-wall-128`
Benchmark id: `jump-point-search/corpus/synthetic-chokepoint/corpus-gap-wall-128`
Family: `synthetic-chokepoint`
Slice: `corpus`
Dimensions: `128x128`
Movement model: `4-way`
Cost model: `uniform`
Benchmark reason: `Preserve the existing bootstrap choke-point benchmark`

## Outcome

- Optimal path cost: `254`
- Walkable cells: `16257`
- Cells on some shortest path: `8192`
- Surface share of walkable cells: `50.39%`
- BFS visited nodes: `16255`
- JPS visited nodes: `254`
- JPS visited nodes / shortest-path-surface cells: `0.03`

## Any Shortest Path Surface

- Straight corridor cells: `1`
- Branch cells: `8187`
- Elbow-turn cells: `4`
- Dead-end cells: `0`
- Branch-cell share on surface: `99.94%`
- Straight-corridor share on surface: `0.01%`

## One Concrete BFS Shortest Path

- BFS path steps: `255`
- Straight corridor steps: `1`
- Branch steps: `251`
- Elbow-turn steps: `3`
- Dead-end steps: `0`
- Branch-step share on BFS path: `98.43%`
- Straight-corridor step share on BFS path: `0.39%`
