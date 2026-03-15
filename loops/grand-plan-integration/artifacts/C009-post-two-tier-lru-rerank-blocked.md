# C009 -- Post-two-tier-LRU rerank (blocked)

## Summary

`grand-plan-integration/C009` reranked the next move after
`tra-star-waypoint-database-two-tier-lru-v0` landed.

Outcome: `blocked`.

No implementation-ready next packet was emitted.

## Comparison result

- `field-d-star-v0`: still deferred because no bounded float/interpolated
  replanning-surface widening packet is narrowed enough to emit.
- practical-navmesh next descendant: still the leading immediate lane in
  boundedness, but the next concrete post-two-tier-LRU descendant is not yet
  selected.

## Single unresolved control-plane gap

One concrete reuse-first post-two-tier-LRU practical-navmesh descendant is not
selected yet.

## Smallest honest next move

Run one short post-two-tier-LRU practical-navmesh narrowing cycle that selects
exactly one concrete reuse-first descendant.

## Explicit defers

- `field-d-star-v0` until bounded float/interpolated widening scope is narrowed
- scored/cost-aware waypoint-policy families unless one is selected alone
- broader multi-tier policy families beyond one fixed packet
- hybrid waypoint-plus-bundle packets
- mesh-repartitioning and broad family rebundling
