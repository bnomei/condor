# Design -- tra-star-waypoint-database-cost-aware-eviction-v0

## Summary

Implement one bounded deterministic fixed-formula cost-aware waypoint eviction
descendant for prepared `TRA*` after the two-tier-LRU packet.

## Why this packet now

- It is the smallest concrete post-two-tier-LRU reuse-first follow-on.
- It adds one bounded eviction-priority refinement without introducing broader
  scoring-family bundles.
- It stays on landed prepared substrate and current navmesh preprocess/query
  benchmark-report surfaces.

## Planned shape

- Extend prepared `TRA*` waypoint retention with one deterministic fixed
  eviction score formula.
- Reuse existing portal/connectivity-derived waypoint candidates and existing
  recency/retention state from the two-tier-LRU baseline.
- Keep formula fixed in this packet (no runtime tuning matrix).

## Semantics

- Preserve invalid/no-path/query endpoint semantics.
- Preserve walkable output path guarantees.
- Keep behavior bounded to one fixed formula in this packet.

## Explicit defers

- broader scored/cost-aware waypoint-policy families beyond this fixed formula
- broader multi-tier policy families and family rebundling
- hybrid waypoint-plus-bundle packets
- mesh-repartitioning and broad family rebundling
- non-practical-navmesh branches including `field-d-star-v0`
