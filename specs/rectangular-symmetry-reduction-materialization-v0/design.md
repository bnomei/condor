# Design -- rectangular-symmetry-reduction-materialization-v0

## Summary

Materialize the reduced room structure used by
`RectangularSymmetryReduction` so the algorithm pays the room-geometry cost once
per query instead of repeatedly rediscovering the same connectivity during
successor expansion.

This spec stays within:

- `src/`
- `tests/`
- `benches/`
- `examples/`
- `artifacts/benchmark-reports/`

It does not change the public crate API, the frozen scenario-pack format,
weighted-terrain semantics, diagonal movement, or the current benchmark-report
schema.

## Discovery Findings

- `C015` proved that the RSR search shape is real: visited-node counts collapse
  on rooms and chokepoints, but runtime was dominated by implementation
  overhead.
- `C016` proved that internal bookkeeping is a real part of that cost:
  parent-only reconstruction and lighter successor materialization improved RSR
  runtime on all five benchmark scenarios, including:
  - rooms: `6578.91 us` -> `2036.66 us`
  - warehouse: `15776.86 us` -> `5654.07 us`
  - gap-wall: `11905.79 us` -> `4021.40 us`
- The remaining loss is structural, not correctness-related:
  - `RoomDecomposition::new` still discovers room geometry at query time.
  - large-room connectivity is still recovered repeatedly from room bounds.
  - query-specific start/goal adapter logic is mixed into expansion-time room
    traversal instead of using a pre-shaped reduced view.
- The repo already has the validation plumbing needed for this bounded packet:
  - shared correctness fixture pack
  - reusable path-validation helpers
  - manifest-backed baseline bench
  - canonical report capture and pairwise comparison artifacts

## Proposed Shape

- Keep `RectangularSymmetryReduction` as the public algorithm type.
- Refactor its internal search setup into a materialized representation built
  once per query. That representation should include:
  - room membership by grid index
  - the kept reduced nodes for each room
  - reusable reduced adjacency or target lists for perimeter-to-perimeter macro
    moves
  - reusable query adapters for inserted start/goal nodes so expansion does not
    rediscover the same connection points every time those nodes are touched
- Preserve the current parent-index path reconstruction approach from `C016`;
  this packet should not reintroduce stored per-edge path segments.
- Prefer precomputed index-based adjacency over repeated point-level geometry
  scans inside `for_each_successor`.
- Keep `visited_nodes` semantics stable by preserving the current search-node
  accounting even if the internal representation is reorganized.
- Reuse the existing benchmark/report flow. The loop will decide the keep/revert
  outcome after a fresh capture wave; this spec only needs to make the new
  implementation measurable through the same artifacts.

## Verification Plan

- `cargo test`
- `cargo check --benches`
- `cargo bench --bench baseline`
- `cargo run --example capture_benchmark_report -- rectangular-symmetry-reduction artifacts/benchmark-reports/rectangular-symmetry-reduction-scenario-pack-v0-alpha.json`
- `cargo fmt --all`
- `cargo clippy --all-targets --all-features -- -D warnings`

## Escalation Notes

- If a reusable materialized representation clearly wants a new internal module
  or shared preprocessed-grid layer, split that internal refactor from the query
  algorithm logic without expanding the public API.
- If the packet needs a persistent cross-query cache to be worthwhile, stop and
  return to the loop; that is broader than this spec's one-query materialization
  scope.
