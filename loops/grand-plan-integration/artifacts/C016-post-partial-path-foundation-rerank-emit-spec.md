# C016 post-partial-path-foundation rerank emit-spec

Date: 2026-03-16
Loop: `grand-plan-integration`
Cycle: `C016`
Status: `emit-spec`
Spec emitted: `field-d-star-partial-path-v0`

## Baseline

- `partial-path-replanning-foundation-v0` is now landed on the interpolated
  replanning lane.
- The post-cost-aware practical-navmesh branch remains parked and still
  narrowed only to broader scored/cost-aware versus broader multi-tier
  families.

## Ranked next bounded order

1. `field-d-star-partial-path-v0`
2. post-cost-aware practical-navmesh follow-on
3. fallback return-surface follow-on
4. broader replanning rebundling

## Why this packet is honest now

- the partial-path foundation resolved the explicit shared return-surface
  blocker on the interpolated replanning lane
- direct `FieldDStar` partial-path work now reuses a landed result/helper/trace
  substrate instead of inventing a packet boundary
- fallback still remains broader and more ambiguous than one direct
  partial-path descendant
- the practical-navmesh branch still remains parked at family-level buckets
