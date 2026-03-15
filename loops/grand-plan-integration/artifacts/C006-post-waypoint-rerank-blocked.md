# C006 -- Post-waypoint rerank (blocked)

## Summary

`grand-plan-integration/C006` compared the three candidate next moves after
`tra-star-waypoint-database-static-v0` landed:

1. emit a bounded replanning-surface packet under the `FieldDStar` branch
2. prioritize another smaller practical-navmesh narrowing step
3. mark `blocked`

Outcome: `blocked`.

No implementation-ready spec was emitted in this cycle.

## Why `emit-spec` is not honest yet

- `field-d-star-v0` remains explicitly deferred behind float/interpolated
  movement and evaluation widening.
- The current control plane does not yet narrow that widening into one bounded
  implementation-ready packet with explicit stable scope and no policy bundle.
- Emitting a new replanning packet now would be an ad hoc guess, not a
  repo-grounded narrowed successor.

## Why practical-navmesh narrowing is the leading next move

- `post-tra-star-selection` and `waypoint-database-selection` resolved the
  first two bounded descendants (`tra-star-portal-transition-cache-v0` and
  `tra-star-waypoint-database-static-v0`).
- After waypoint-static landed, practical-navmesh still has multiple deferred
  post-waypoint policy branches and no selected concrete next packet.
- A short follow-on narrowing loop is smaller and more honest than guessing a
  direct successor or reopening broad family rebundling.

## Single unresolved control-plane gap

One concrete post-waypoint practical-navmesh descendant is not yet selected.

## Next move

Run `loops/post-waypoint-selection/` `C001` and select exactly one concrete
reuse-first post-waypoint practical-navmesh descendant, while keeping
`field-d-star-v0` deferred until its widening packet is itself narrowed.
