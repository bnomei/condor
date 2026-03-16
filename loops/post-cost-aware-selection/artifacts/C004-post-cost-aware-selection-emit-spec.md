# C004 -- post-cost-aware practical-navmesh selection (emit-spec)

## Outcome

- Status: `emit-spec`
- Emitted packet: `specs/tra-star-waypoint-database-fixed-admission-threshold-v0/`
- First task: `T001`

## Ranked comparison (reuse-first variants only)

1. `tra-star-waypoint-database-fixed-admission-threshold-v0` (selected)
2. alternate admission/retention waypoint-policy families beyond one fixed
   threshold packet (deferred)
3. broader scored/cost-aware policy families beyond the landed fixed formula
   (deferred)
4. broader multi-tier waypoint-policy families beyond bounded descendants
   (deferred)

## Why the selected descendant is smallest and honest now

- The user-selected decision boundary narrows the remaining practical-navmesh
  ambiguity to one concrete admission slice instead of reopening the broader
  family question.
- The landed cost-aware packet already supplies the segmented probation/
  protected cache shape and deterministic portal-cost signal required for one
  admission-only refinement.
- The repo's starter navmesh fixtures distinguish `2.0` and `3.0` portal
  widths, so a fixed `2.5` threshold is concrete and testable on current
  surfaces without widening the public contract.

## Explicit defers

- alternate admission/retention waypoint-policy families beyond one fixed
  threshold packet
- broader scored/cost-aware policy families beyond the landed fixed formula
- broader multi-tier policy families and family rebundling
- hybrid waypoint-plus-broader-cache-family bundles
- mesh-repartitioning and other substrate-changing practical-navmesh work
- non-practical-navmesh lanes, including replanning rebundling
