# C011 -- post-interpolated rerank emit-spec

## Baseline

- `interpolated-replanning-foundation-v0` is now landed and validated.
- `field-d-star-v0` was previously deferred only because the repo lacked a
  sibling float/interpolated replanning surface.
- The post-cost-aware practical-navmesh branch remains parked because the
  remaining repo-grounded options are still family-level buckets rather than
  one concrete descendant.

## Decision

Emit `specs/field-d-star-v0/` as the next ready bounded packet.

## Why this is now honest

- the explicit control-plane blocker on the replanning lane is resolved
- the repo now has a stable interpolated replanning contract, trace pack, and
  distinct capture/report surface
- `field-d-star-v0` can now be framed as a descendant on that landed lane
  instead of another surface-widening packet
- the practical-navmesh lane still has no concrete post-cost-aware descendant
  to outrank it

## Keep deferred

- post-cost-aware practical-navmesh follow-ons until one concrete descendant
  can be emitted honestly
- moving-goal `FieldDStar` variants
- broader replanning family rebundling
