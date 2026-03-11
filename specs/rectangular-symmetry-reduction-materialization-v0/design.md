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
  - rooms: `6578.91 us` -> `224.95 us`
  - warehouse: `15776.86 us` -> `605.17 us`
  - gap-wall: `11905.79 us` -> `261.77 us`
- `C017` reverted an eager full-graph adjacency materialization candidate after
  it regressed every frozen-pack scenario. This spec must not materialize the
  whole reduced graph up front for untouched rooms or slices.
- `C019` reverted a decomposition-side row-run cache candidate after it
  regressed every isolated RSR slice. This spec should not broaden into
  upfront decomposition precompute that is disconnected from touched-room reuse.
- `C020` reverted a wider room-edge direct-index emission candidate after it
  improved some isolated slices but regressed the rooms specialist slice too
  sharply.
- `C021` reverted a stricter macro-edge-only direct-index candidate after it
  improved density and rooms but regressed warehouse, gap-wall, and comb too
  heavily. This spec should not collapse into emitter-level index rewrites as a
  substitute for query-local structure reuse.
- `C022` reverted a query-local touched-room materialization candidate after
  even the lazy side-cache form regressed every isolated RSR slice. This spec
  should not assume that per-room macro-target materialization is still the
  most promising remaining RSR path.
- `C023` kept query-local inserted-endpoint adapters after the isolated RSR
  wave improved four slices and held density within noise, while the refreshed
  shared wave preserved the current portfolio standing. That means the adapter
  subset is real value, but the remaining room-side materialization space is
  much smaller than this spec originally assumed.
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
- Refactor its internal search setup into a selectively materialized
  representation built once per query or once per touched room. That
  representation should include:
  - room membership by grid index
  - the kept reduced nodes for each room
  - reusable room-local adjacency or target lists for perimeter-to-perimeter
    macro moves without eagerly precomputing untouched rooms
  - reusable query adapters for inserted start/goal nodes so expansion does not
    rediscover the same connection points every time those nodes are touched
- Preserve the current parent-index path reconstruction approach from `C016`;
  this packet should not reintroduce stored per-edge path segments.
- Prefer lazy or room-local index-based reuse over repeated point-level geometry
  scans inside `for_each_successor`, but do not precompute the full reduced
  graph for untouched rooms, do not add broader decomposition-side caches as a
  substitute, do not frame the packet as emitter-only direct-index cleanup, and
  do not retry the touched-room side-cache shape that `C022` already rejected.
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
