# Design — ta-star-v0

## Bounded descendant

`ta-star-v0` is the second pragmatic navmesh descendant after
`channel-search-v0`. The packet stays intentionally narrow: it introduces only
the repeated-refinement sibling of the family on top of the already-landed
static navmesh substrate.

Normative cut for this packet:
- `TA*` only
- static navmesh
- single-query repeated refinement
- deterministic refinement order and stop rule
- reuse the existing query validation, corridor extraction, and funnel or
  string-pulling substrate
- no `TRA*`
- no offline or persistent preprocessing-heavy acceleration
- no cross-query state reuse
- no rebundled `Channel Search` / `TA*` / `TRA*` family rollout

Repo-grounded interpretation for this packet:
- `ChannelSearch` already proves the single-shot corridor and walkability path.
- `Polyanya` already provides the exact online navmesh reference on the same
  substrate.
- `TA*` is therefore the next honest bounded packet only if it is specified as
  per-query repeated refinement that can be judged against those existing
  surfaces without introducing a second control-plane packet.

## Approach

1. Validate the query through the existing `Navmesh::query` surface.
2. Reuse the current `ChannelSearch` corridor search, or extract the shared
   corridor-seeding helper it already embodies, to obtain one deterministic
   cell sequence for the query.
3. Materialize a `NavmeshCorridor` from that cell sequence.
4. Build one deterministic initial waypoint chain for the corridor.
5. Apply bounded repeated refinement to that same query-local chain. Each
   accepted refinement must preserve walkability and must not worsen the
   current path cost.
6. Stop when a full refinement pass finds no improvement or the bounded
   refinement budget is exhausted.
7. Run the resulting chain through the existing funnel or string-pulling helper
   and return the final polyline.

The implementation may choose the lightest internal refinement operator that
satisfies these requirements, but it must remain query-local. If the chosen
policy needs offline preprocessing, persistent caches, corridor databases, or
multi-query reuse, the packet is mis-scoped and must stop for a new control-
plane decision instead of widening quietly into `TRA*`.

## Reuse targets

- `src/algorithms/channel_search.rs`
- `src/navmesh/mod.rs`
- `src/navmesh/corridor.rs`
- `src/navmesh/funnel.rs`
- `src/polyanya.rs`
- `tests/channel_search_v0.rs`
- `tests/practical_navmesh_v0.rs`

## Deferred work

The following remain explicitly deferred:
- `TRA*`
- offline or persistent preprocessing-heavy acceleration
- repeated-refinement reuse across queries
- family-wide benchmark or leaderboard rollout for multiple pragmatic navmesh
  descendants at once
- rebundling `Channel Search`, `TA*`, and `TRA*` into one packet

## Verification plan

- add deterministic correctness coverage for the bounded descendant
- verify `TA*` stays walkable on the current navmesh starter pack
- verify `TA*` never reports a worse path cost than `ChannelSearch` on the
  bounded benchmark pack
- wire report capture only as needed for this single descendant
- run `cargo fmt --all`
- run `cargo clippy --all-targets --all-features -- -D warnings`
