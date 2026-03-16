# C001 partial-path return-surface boundary blocked

Date: 2026-03-16
Loop: `partial-path-return-surface-selection`
Cycle: `C001`
Status: `blocked`
Spec emitted: none

## Goal

Define one bounded partial-path or fallback replanning return-surface packet on
the landed interpolated replanning lane.

## Outcome

No bounded packet is honest yet.

## Unresolved packet boundary

The repo still does not make these boundaries explicit enough to emit a spec:

1. whether `partial-path` and `fallback` are one packet or two distinct packet
   families
2. how the new return surface should coexist with both:
   - fixed-goal interpolated replanning
   - mutable-goal interpolated replanning
3. whether the current moving-goal and fixed-goal capture/report substrate can
   remain shared or whether the return-surface change would force another
   sibling reporting surface

## Why blocked is honest

- `grand-plan-integration/C015` already proved this branch outranks
  post-cost-aware practical-navmesh.
- The current control plane still describes only a broader semantics decision,
  not one concrete packet boundary.
- Emitting a spec here would guess the return contract instead of reusing a
  landed control-plane decision.

## Exact next move

Keep this loop parked until one specific partial-path or fallback
return-surface slice is documented strongly enough to emit without guessing.
