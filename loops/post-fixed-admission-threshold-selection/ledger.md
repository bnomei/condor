# Loop Ledger -- post-fixed-admission-threshold-selection

Meta:
- Loop: post-fixed-admission-threshold-selection -- post-`tra-star-waypoint-database-fixed-admission-threshold-v0` practical-navmesh descendant narrowing
- Kind: explore
- Status: completed
- Mutable surfaces:
  - `loops/post-fixed-admission-threshold-selection/`
  - `specs/index.md` (emit-spec only)
  - `specs/_handoff.md`
  - `loops/_handoff.md`
  - `docs/grand-plan-v1.md` (emit-spec + rerank-change only)
  - `specs/` (exactly one new `specs/<id>/` on emit-spec)
- Resource locks:
  - none

## Current baseline

- `tra-star-waypoint-database-fixed-admission-threshold-v0` is landed.
- `grand-plan-integration/C020` is blocked on one unresolved post-threshold practical-navmesh descendant selection gap.
- Allowed comparison is restricted to reuse-first practical-navmesh variants.

## Best known result

- `C001` completed with `emit-spec` and emitted
  `tra-star-waypoint-database-fixed-promotion-rule-v0`.

## Latest cycle result

- `C001` completed with `emit-spec`.
- Emitted spec:
  `specs/tra-star-waypoint-database-fixed-promotion-rule-v0/`.
- Smallest honest next move after this control-plane step: implement the
  emitted packet and rerun `grand-plan-integration` from the new baseline.

## Active hypothesis

- The smallest honest post-threshold packet should be one fixed promotion rule
  on top of the landed fixed-admission threshold and segmented cost-aware cache
  shape, because the repo already exposes deterministic retained probation and
  protected segments without requiring another public-surface change.

## In Flight

- None.

## Blocked

- None.

## Next cycle

- No additional selection cycle is needed from this baseline.
- Recommended next action: rerun `grand-plan-integration` after
  `tra-star-waypoint-database-fixed-promotion-rule-v0` lands.

## Spec candidates

- Selected:
  - `tra-star-waypoint-database-fixed-promotion-rule-v0`
- Deferred nearest alternatives:
  - alternate promotion-rule waypoint-policy families beyond one fixed rule
    packet
  - alternate admission-threshold waypoint-policy families beyond the landed
    fixed threshold
  - broader scored/cost-aware policy families beyond the landed fixed formula
  - broader multi-tier waypoint-policy families beyond bounded descendants
  - hybrid waypoint-plus-bundle packets
  - mesh-repartitioning substrate work

## Notes

- Comparison stayed constrained to reuse-first practical-navmesh descendants on
  landed prepared substrate and current navmesh preprocess/query benchmark-
  report surfaces.
- Emitting another spec from this baseline would require inventing a concrete
  descendant name beyond repository evidence.

## 2026-03-16 — C001 emit-spec

- `C001` completed with `emit-spec`.
- Selected descendant:
  - `tra-star-waypoint-database-fixed-promotion-rule-v0`
- Why this boundary is honest now:
  - the user-selected decision boundary constrains the remaining practical-
    navmesh ambiguity below the fixed-admission-threshold packet to one fixed
    promotion slice rather than reopening the broader family question
  - the landed fixed-admission-threshold packet already provides the thresholded
    segmented cache shape and deterministic cost signal needed for one
    promotion-only refinement
  - the current retained probation/protected counters make a fixed two-hit
    promotion rule concrete and testable on current surfaces without widening
    the public contract
- Smallest honest next move: implement
  `specs/tra-star-waypoint-database-fixed-promotion-rule-v0/` `T001`.
