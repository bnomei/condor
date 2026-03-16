# C002 partial-path foundation emit-spec

Date: 2026-03-16
Loop: `partial-path-return-surface-selection`
Cycle: `C002`
Status: `emit-spec`
Spec emitted: `partial-path-replanning-foundation-v0`

## Decision

Emit one bounded partial-path packet, not fallback.

## Why this boundary is honest

- partial-path is narrower than fallback
- one shared result/helper packet fits both the fixed-goal and mutable-goal
  interpolated replanning surfaces already landed in the repo
- the packet can reuse the current interpolated capture/report family instead
  of forcing a broader fallback redesign

## Deferred

- fallback return-surface work
