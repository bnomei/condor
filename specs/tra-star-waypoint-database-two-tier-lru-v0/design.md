# Design -- tra-star-waypoint-database-two-tier-lru-v0

## Summary

Implement one bounded fixed-capacity two-tier segmented-LRU waypoint retention
descendant for prepared `TRA*` after the single-tier adaptive-LRU packet.

## Why this packet now

- It is the smallest concrete post-adaptive-LRU reuse-first follow-on.
- It adds one bounded retention-structure refinement without introducing scored
  policy controls or broader family composition.
- It stays on landed prepared substrate and current navmesh preprocess/query
  benchmark-report surfaces.

## Planned shape

- Extend prepared `TRA*` waypoint handling with one fixed-capacity segmented
  policy containing `probation` and `protected` recency tiers.
- New entries enter `probation`; hits promote into `protected`; pressure in
  `protected` demotes least-recent entries back to `probation`; pressure in
  `probation` evicts least-recent entries.
- Reuse existing portal/connectivity-derived waypoint candidates and current
  keying surfaces.

## Semantics

- Preserve invalid/no-path/query endpoint semantics.
- Preserve walkable output path guarantees.
- Keep behavior bounded to one fixed two-tier policy in this packet.

## Explicit defers

- scored/cost-aware waypoint eviction policy families
- broader multi-tier policy families beyond this fixed two-tier shape
- hybrid waypoint-plus-bundle packets
- mesh-repartitioning and broad family rebundling
- non-practical-navmesh branches including `field-d-star-v0`
