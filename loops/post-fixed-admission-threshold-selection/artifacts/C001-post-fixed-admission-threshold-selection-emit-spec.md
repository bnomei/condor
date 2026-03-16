# C001 -- post-fixed-admission-threshold practical-navmesh selection (emit-spec)

## Outcome

- Status: `emit-spec`
- Emitted packet: `specs/tra-star-waypoint-database-fixed-promotion-rule-v0/`
- First task: `T001`

## Ranked comparison (reuse-first variants only)

1. `tra-star-waypoint-database-fixed-promotion-rule-v0` (selected)
2. alternate promotion-rule waypoint-policy families beyond one fixed rule
   packet (deferred)
3. alternate admission-threshold waypoint-policy families beyond the landed
   fixed threshold (deferred)
4. broader scored/cost-aware policy families beyond the landed fixed formula
   (deferred)
5. broader multi-tier waypoint-policy families beyond bounded descendants
   (deferred)

## Why the selected descendant is smallest and honest now

- The user-selected decision boundary narrows the remaining practical-navmesh
  ambiguity below the fixed-admission-threshold packet to one concrete
  promotion slice instead of reopening the broader family question.
- The landed fixed-admission-threshold packet already supplies the thresholded
  segmented probation/protected cache shape and deterministic portal-cost
  signal required for one promotion-only refinement.
- The repo already exposes retained probation/protected counts, so a fixed
  two-hit promotion rule is concrete and testable on current surfaces without
  widening the public contract.

## Explicit defers

- alternate promotion-rule waypoint-policy families beyond one fixed rule
  packet
- alternate admission-threshold waypoint-policy families beyond the landed
  fixed threshold
- broader scored/cost-aware policy families beyond the landed fixed formula
- broader multi-tier policy families and family rebundling
- hybrid waypoint-plus-broader-cache-family bundles
- mesh-repartitioning and other substrate-changing practical-navmesh work
- non-practical-navmesh lanes, including replanning rebundling
