# Design

## Summary

Keep the public search request shape intact while widening the grid and path
contracts:

- `Grid` gains per-cell traversal costs for walkable cells
- `Path` stores explicit total cost
- existing uniform-cost algorithms keep using `Path::from_steps(...)`
- `Dijkstra` becomes the first algorithm to use weighted traversal costs

## Boundaries

- Do not redesign the canonical benchmark pack in this packet.
- Do not retrofit existing uniform-cost algorithms to weighted semantics here.
- Do not change the current movement model; this remains 4-way.
- Do not change the public `SearchRequest` shape.

## Key choices

- Traversal cost is paid on entry into a walkable neighbor.
- Start cost remains zero.
- Default walkable-cell traversal cost remains `1`, so current uniform behavior
  stays intact.
- `Path::from_steps_with_cost(...)` carries explicit cost for weighted
  algorithms, while `Path::from_steps(...)` remains the uniform convenience
  constructor.

## Verification

- `cargo fmt --all`
- `cargo test`
- `cargo check --benches`
- `cargo clippy --all-targets --all-features -- -D warnings`
