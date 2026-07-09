# Subgoal Graph Foundation v0

Prepared static-grid consumer for **G-PREP-GRID** (Wave C).

## Surface

- `SubgoalGraphBuilder` implements `PreprocessedGridBuilder`
- `PreparedSubgoalGraph` implements `PreparedGridSearch`
- Uniform cost 1 only (weighted grids rejected at preprocess)

## Behavior

1. Select subgoals: walkable cells on the map border or adjacent to blocked cells
2. Materialize pairwise shortest-path costs between subgoals via BFS
3. Query injects start/goal into the abstract graph and stitches concrete BFS segments
4. Falls back to online `AStar` when the subgoal set is too small or abstract search fails

## Honesty

This is a **correctness-first foundation**. Capture reports use
`acceleration_claim = none-until-large-map-evidence`. Do not claim large-map
speedups until atlas/community packs show real wins.

## Evidence

```sh
cargo run --example capture_preprocessed_grid_report
```

Evidence lane: `subgoal-graph-foundation` in
`artifacts/benchmark-reports/static-prepared-grid-foundation-v0.json`.
