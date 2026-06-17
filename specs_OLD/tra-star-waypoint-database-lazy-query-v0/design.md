# Design -- tra-star-waypoint-database-lazy-query-v0

## Summary

Implement one bounded query-local lazy waypoint insertion descendant for
prepared `TRA*` after the static waypoint-database packet. The descendant
reuses landed prepared portal/connectivity substrate and current navmesh
preprocess/query benchmark-report surfaces.

## Why this packet now

- It is the smallest remaining reuse-first practical-navmesh variant after
  `tra-star-waypoint-database-static-v0`.
- It outranks adaptive or multi-tier waypoint families because those require
  additional runtime policy controls beyond one bounded follow-on packet.
- It outranks hybrid waypoint-plus-bundle variants because those still bundle
  multiple policy decisions.

## Planned shape

- Extend `TRA*` waypoint handling with one query-local lazy insertion path.
- Source lazy waypoint candidates from existing prepared connectivity data.
- Keep insertion state scoped to one query execution path.
- Reuse current navmesh query validation and report capture surfaces.

## Determinism and semantics

- Preserve existing invalid-start/invalid-goal/no-path semantics.
- Preserve start/goal endpoint guarantees for emitted paths.
- Keep behavior deterministic for identical inputs within the packet scope.

## Evaluator reuse

- Reuse current navmesh benchmark pack capture and pairwise reporting paths.
- Capture bounded preprocess/query evidence for the new descendant.

## Explicit defers

- adaptive eviction and multi-tier waypoint policy families
- cross-query persistent waypoint policy bundles
- hybrid waypoint-plus-broader cache-family packets
- mesh-repartitioning or other substrate-changing practical-navmesh work
- non-practical-navmesh branches including `field-d-star-v0`
