# C032 Weighted Grid And Dijkstra Keep

Captured for `pathfinding-algorithm-bakeoff/C032`.

## Hypothesis

After closing the remaining high-leverage uniform-cost infrastructure and RSR
work, the best next packet is to widen the core request/result contract to
weighted terrain and land `Dijkstra` as the first weighted baseline instead of
continuing to search for one more uniform-cost specialist.

## Validation

- `cargo fmt --all`
- `cargo test`
- `cargo check --benches`
- `cargo clippy --all-targets --all-features -- -D warnings`

## Results

Kept packet:

- explicit path cost is now part of the core `Path` contract
- `Grid` now supports per-cell traversal costs for walkable cells
- `Dijkstra` now exists as the first weighted shortest-path algorithm
- `Dijkstra` passes the existing uniform correctness pack
- weighted executable toy fixtures now exist for detour, chokepoint, and
  unreachable cases

This widens the project’s problem model without forcing the canonical benchmark
pack to change immediately.

## Decision

- Keep the weighted foundation plus `Dijkstra` packet.
- Close `weighted-grid-and-dijkstra-v0`.
- Point the next cycle at weighted fixture and benchmark-pack selection rather
  than immediately adding another algorithm to the old uniform-cost bakeoff.
