# C010 -- Post-cost-aware rerank (blocked)

## Outcome

- Status: `blocked`
- Emitted packet: none

## Comparison result

- `field-d-star-v0`: still deferred because no bounded float/interpolated
  replanning-surface widening packet is implementation-ready.
- practical-navmesh next descendant: still the leading immediate lane in
  boundedness, but the remaining post-cost-aware choices are still family-level
  buckets rather than one concrete descendant.

## Unresolved gap

One concrete reuse-first post-cost-aware practical-navmesh descendant is not
yet selected.

## Smallest honest next move

Run one short post-cost-aware practical-navmesh narrowing cycle that checks
whether repo evidence can narrow one concrete descendant. If the loop still
finds only family-level branches, keep the lane blocked rather than inventing a
packet.

## Explicit defers

- `field-d-star-v0` until bounded float/interpolated widening scope is narrowed
- broader scored/cost-aware waypoint-policy families unless one concrete
  descendant is selected alone
- broader multi-tier waypoint-policy families unless one concrete descendant is
  selected alone
- hybrid waypoint-plus-cache-family bundles
- mesh-repartitioning and other substrate-changing practical-navmesh work
