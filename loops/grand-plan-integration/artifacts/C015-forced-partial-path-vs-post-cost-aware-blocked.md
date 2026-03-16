# C015 forced partial-path-vs-post-cost-aware rerank blocked

Date: 2026-03-16
Loop: `grand-plan-integration`
Cycle: `C015`
Status: `blocked`
Spec emitted: none

## Forced comparison set

1. one bounded partial-path or fallback replanning return-surface packet
2. one concrete post-cost-aware practical-navmesh descendant

## Decision

- Emit no new spec.
- Keep both candidates blocked.

## Why partial-path or fallback still fails boundedness

- The repo evidence still names only a broader return-surface decision, not
  one concrete descendant packet.
- No repo-grounded packet boundary exists yet for how partial paths,
  fallback results, and current fixed-goal or moving-goal result semantics
  should coexist on the interpolated replanning lane.
- Emitting a spec here would invent the return surface instead of reusing a
  landed control-plane decision.

## Why post-cost-aware practical-navmesh still fails boundedness

- The narrowed evidence remains exactly what `post-cost-aware-selection/C001`
  already recorded: broader scored/cost-aware waypoint-policy families versus
  broader multi-tier families.
- No single reuse-first post-cost-aware descendant is documented strongly
  enough to emit without guessing the policy slice.

## Exact next move

- Keep `grand-plan-integration` parked until one of these two branches gains
  one concrete bounded descendant:
  - a specific partial-path or fallback return-surface packet on the
    replanning lane, or
  - one concrete post-cost-aware practical-navmesh policy slice.
