# C001 -- post-fixed-promotion practical-navmesh selection (emit-spec)

## Outcome

- Status: `emit-spec`
- Emitted packet: `specs/tra-star-waypoint-database-fixed-demotion-rule-v0/`
- First task: `T001`

## Ranked comparison (reuse-first variants only)

1. `tra-star-waypoint-database-fixed-demotion-rule-v0` (selected)
2. alternate demotion-rule waypoint-policy families beyond one fixed rule
   packet (deferred)
3. alternate promotion-rule waypoint-policy families beyond the landed fixed
   rule (deferred)
4. alternate admission-threshold waypoint-policy families beyond the landed
   fixed threshold (deferred)
5. broader scored/cost-aware policy families beyond the landed fixed formula
   (deferred)

## Why the selected descendant is smallest and honest now

- The user-selected decision boundary narrows the remaining practical-navmesh
  ambiguity below the fixed-promotion-rule packet to one concrete demotion
  slice instead of reopening the broader family question.
- The landed fixed-promotion-rule packet already supplies the thresholded
  promoted probation/protected cache shape and deterministic overflow point
  required for one demotion-only refinement.
- The repo can prove least-recently-used protected overflow eviction with a
  small-capacity test on the existing navmesh substrate without widening the
  public contract.

## Explicit defers

- alternate demotion-rule waypoint-policy families beyond one fixed rule
  packet
- alternate promotion-rule waypoint-policy families beyond the landed fixed
  rule
- alternate admission-threshold waypoint-policy families beyond the landed
  fixed threshold
- broader scored/cost-aware policy families beyond the landed fixed formula
- broader multi-tier policy families and family rebundling
- hybrid waypoint-plus-broader-cache-family bundles
- mesh-repartitioning and other substrate-changing practical-navmesh work
- non-practical-navmesh lanes, including replanning rebundling
