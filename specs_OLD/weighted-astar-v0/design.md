# Design -- weighted-astar-v0

## Summary

The weighted benchmark lane is now evaluator-ready because the repo has:

- weighted traversal-cost support in the core grid/path contract
- deterministic weighted toy fixtures
- a frozen weighted benchmark manifest
- a canonical weighted `Dijkstra` report artifact

The next highest-leverage bounded packet is therefore weighted `AStar`, not
another harness packet.

## Proposed Shape

- Generalize `src/algorithms/astar.rs` from unit-cost expansion to weighted
  traversal-cost expansion.
- Keep Manhattan distance as the heuristic lower bound for the current 4-way
  model because every walkable step costs at least `1`.
- Preserve the current uniform behavior on default-cost grids.
- Return explicit weighted total cost through `Path::from_steps_with_cost(...)`
  when the discovered route is found on weighted terrain.
- Update weighted inspection helpers so diagnostic-only paths do not keep
  assuming unit-cost reverse distances.
- Extend the weighted correctness and capture-path tests so `AStar` is proven
  on the same weighted toy cases already used for `Dijkstra`.
- Extend the weighted benchmark and report-capture lane so `AStar` can be
  measured and emitted against `weighted-benchmark-pack-v0-alpha`.

## Boundaries

- Do not change the weighted benchmark manifest contents in this packet.
- Do not widen the public movement model beyond the current 4-way contract.
- Do not open diagonal heuristics, alternative weighted heuristics, or
  tie-break tuning as separate experiments here.
- Do not reopen continuous-polygonal planning or TFS here.

## Discovery Findings

- The current `AStar` implementation already has the right frontier shape,
  parent tracking, and exported surface; the main semantic gap is that it pays
  a unit edge cost (`+ 1`) instead of the grid traversal cost.
- The current weighted toy fixtures already exercise the three right weighted
  oracle classes for a second algorithm: cheaper detour, forced expensive
  chokepoint, and unreachable.
- The current weighted benchmark artifact
  `artifacts/benchmark-reports/dijkstra-weighted-benchmark-pack-v0-alpha.json`
  gives the repo a stable comparison anchor, so weighted `AStar` can now land
  as an algorithm packet instead of a tooling packet.
- The current pack-aware benchmark capture flow is already the right reuse
  surface; it only needs to admit weighted `AStar` as a valid algorithm for
  the weighted pack.

## Verification

- `cargo test`
- `cargo check --benches`
- `cargo bench --bench baseline`
- `cargo run --example capture_benchmark_report -- weighted astar`
- `cargo fmt --all`
- `cargo clippy --all-targets --all-features -- -D warnings`
