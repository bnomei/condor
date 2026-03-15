# Design -- tra-star-waypoint-database-adaptive-lru-v0

## Summary

Implement one bounded fixed-capacity adaptive LRU waypoint retention descendant
for prepared `TRA*` after the lazy-query waypoint packet.

## Why this packet now

- It is the smallest concrete post-lazy-query reuse-first follow-on.
- It adds one bounded adaptive retention policy without introducing broader
  family policy composition.
- It stays on landed prepared substrate and current navmesh preprocess/query
  benchmark-report surfaces.

## Planned shape

- Extend prepared `TRA*` waypoint handling with one fixed-capacity LRU
  retention map keyed by cell transition context.
- Reuse existing portal/connectivity-derived waypoint candidates.
- Keep policy single-tier and deterministic for identical query streams.

## Semantics

- Preserve invalid/no-path/query endpoint semantics.
- Preserve walkable output path guarantees.
- Keep behavior bounded to one policy shape in this packet.

## Explicit defers

- multi-tier adaptive waypoint policies
- scored/heuristic eviction policy families
- hybrid waypoint-plus-bundle packets
- mesh-repartitioning and broad family rebundling
- non-practical-navmesh branches including `field-d-star-v0`
