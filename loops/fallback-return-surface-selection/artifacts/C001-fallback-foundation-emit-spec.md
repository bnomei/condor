# C001 fallback foundation emit-spec

Date: 2026-03-16
Loop: `fallback-return-surface-selection`
Cycle: `C001`
Status: `emit-spec`
Spec emitted: `fallback-replanning-foundation-v0`

## Decision

Emit one bounded fallback foundation packet.

## Why this boundary is honest

- `partial-path-replanning-foundation-v0` already landed the shared
  multi-point unreachable progress surface on the interpolated lane.
- The remaining narrower fallback ambiguity is the degenerate start-only
  unreachable witness.
- That split fits both the fixed-goal and mutable-goal interpolated lanes
  without inventing a broader return-contract redesign.

## Deferred

- direct fallback `FieldDStar`
- mutable-start policy
- broader replanning rebundling
- post-cost-aware practical-navmesh

## Exact next move

- Implement `fallback-replanning-foundation-v0`.
