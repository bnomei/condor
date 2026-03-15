# C007 -- Post-lazy-query rerank (blocked)

## Summary

`grand-plan-integration/C007` reranked the next move after
`tra-star-waypoint-database-lazy-query-v0` landed.

Outcome: `blocked`.

No implementation-ready next packet was emitted.

## Comparison result

- `field-d-star-v0`: still deferred because no bounded float/interpolated
  replanning-surface widening packet is narrowed enough to emit.
- practical-navmesh next descendant: still leading in boundedness, but not yet
  narrowed to one concrete post-lazy-query packet.

## Single unresolved control-plane gap

One concrete reuse-first post-lazy-query practical-navmesh descendant is not
selected yet.

## Smallest honest next move

Run `loops/post-lazy-waypoint-selection/` `C001` and select exactly one
concrete reuse-first post-lazy-query practical-navmesh descendant.

## Explicit defers

- `field-d-star-v0` until bounded float/interpolated widening scope is narrowed
- adaptive/multi-tier waypoint policy families unless one is selected alone
- hybrid waypoint-plus-bundle packets
- mesh-repartitioning and broad family rebundling
