# Design — channel-search-v0

## Bounded descendant

`channel-search-v0` is the first pragmatic navmesh descendant after the practical foundation and `Polyanya` substrate work. The packet is intentionally narrower than the deferred `channel-search-family-v0` umbrella.

Normative cut for this packet:
- `Channel Search` only
- static navmesh
- single-shot query
- reuse the existing exact adapter, corridor extraction, and funnel or string-pulling substrate
- no `TA*`
- no `TRA*`
- no preprocessing-heavy acceleration
- no repeated-refinement ladder

## Approach

1. Resolve the start and goal against the existing navmesh adapter or locator surface.
2. Run one bounded graph search over the navmesh connectivity for the current query only.
3. Reconstruct the cell corridor from the predecessor chain.
4. Materialize a `NavmeshCorridor` from the cell sequence.
5. Feed corridor traversal points into the existing funnel or string-pulling helper to produce the final polyline.
6. Return `None` when either endpoint is outside the mesh or no corridor exists.

The implementation may choose the lightest internal search policy that satisfies the requirements, but it must stay within the packet boundary above. If the chosen policy requires preprocessing-heavy indexes, persistent refinement state, or approximation ladders, the packet is wrongly scoped and must stop.

## Reuse targets

- `src/navmesh/corridor.rs`
- `src/navmesh/funnel.rs`
- `src/navmesh/adapter.rs`
- `src/polyanya.rs`
- `tests/practical_navmesh_v0.rs`

## Deferred work

The following remain explicitly deferred to later descendants:
- `TA*`
- `TRA*`
- family-wide benchmark comparisons between multiple pragmatic navmesh descendants
- preprocessing-heavy acceleration surfaces
- repeated-refinement behavior across queries

## Verification plan

- add deterministic correctness coverage for the bounded descendant
- wire report capture only as needed for this single navmesh descendant
- run `cargo clean` during closeout to keep build-artifact pressure low
- run `cargo fmt --all`
- run `cargo clippy --all-targets --all-features -- -D warnings`
