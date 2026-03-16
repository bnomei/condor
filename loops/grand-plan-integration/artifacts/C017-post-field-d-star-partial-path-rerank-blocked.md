# C017 post-field-d-star-partial-path rerank blocked

Date: 2026-03-16
Loop: `grand-plan-integration`
Cycle: `C017`
Status: `blocked`
Spec emitted: none

## Baseline

- `field-d-star-partial-path-v0` is now landed on the interpolated replanning
  lane.
- The post-cost-aware practical-navmesh branch remains parked and still
  narrows only to broader scored/cost-aware versus broader multi-tier
  families.

## Ranked branches from this baseline

1. fallback return-surface follow-on
2. post-cost-aware practical-navmesh follow-on
3. broader replanning rebundling

## Why no packet is honest yet

- fallback now leads the replanning branch, but it still needs a broader
  return-surface decision than one bounded descendant packet
- the practical-navmesh branch remains parked because the repo still documents
  only broader scored/cost-aware versus broader multi-tier families
- broader replanning rebundling remains a family packet rather than one
  bounded slice

## Exact next move

- keep `grand-plan-integration` parked until either one specific fallback
  return-surface packet or one concrete post-cost-aware practical-navmesh
  descendant is documented strongly enough to emit without guessing
