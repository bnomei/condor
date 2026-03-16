# C014 post-moving-goal-FieldDStar rerank blocked

Date: 2026-03-16
Loop: `grand-plan-integration`
Cycle: `C014`
Status: `blocked`
Spec emitted: none

## Baseline

- `field-d-star-moving-goal-v0` is now landed on the mutable-goal
  interpolated replanning lane.
- The post-cost-aware practical-navmesh branch is still parked after
  `post-cost-aware-selection/C001` because its remaining options are still
  broader scored/cost-aware versus broader multi-tier family buckets.

## Ranked branches from this baseline

1. partial-path or fallback replanning follow-on
2. post-cost-aware practical-navmesh follow-on
3. broader replanning rebundling

## Why no packet is honest yet

- The replanning branch is still active, but the remaining partial-path or
  fallback work still needs a broader return-surface decision before one
  bounded descendant can be emitted honestly.
- The practical-navmesh branch remains parked because the repo evidence still
  narrows only to broader scored/cost-aware versus broader multi-tier
  families rather than one concrete descendant.
- Broader replanning rebundling is still a family packet, not one bounded
  implementation slice.

## Decision

- Emit no new spec.
- Keep both branches parked.

## Exact next move

- Reopen only when one concrete bounded descendant is repo-grounded strongly
  enough to avoid inventing a packet:
  - one bounded partial-path or fallback return-surface packet on the
    replanning lane, or
  - one concrete post-cost-aware practical-navmesh descendant.
