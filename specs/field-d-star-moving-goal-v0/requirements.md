# Requirements -- field-d-star-moving-goal-v0

## Scope

Implement the first moving-goal descendant on the landed interpolated
replanning lane by adapting `FieldDStar` to the explicit mutable-goal
contract introduced by `moving-goal-replanning-foundation-v0`, reusing the
moving-goal trace/report surface without widening the integer replanning
lane, adding mutable-start policy, or reopening partial-path/fallback work.

## Requirements

R001. WHEN `field-d-star-moving-goal-v0` lands after
`moving-goal-replanning-foundation-v0`, THE SYSTEM SHALL expose `FieldDStar`
as a concrete replanner on the landed interpolated mutable-goal contract
instead of requiring another request/result-path redesign.

R002. WHEN a goal changes after `FieldDStar` is initialized on the current
interpolated grid model, THE SYSTEM SHALL preserve explicit found, no-path,
and invalid-goal outcomes on the existing continuous-endpoint float-cost
model.

R003. WHEN deterministic validation runs for moving-goal `FieldDStar`, THE
SYSTEM SHALL reuse the existing moving-goal interpolated trace-pack format
instead of requiring another fixture redesign after the foundation packet.

R004. WHEN replanning capture/reporting runs for
`field-d-star-moving-goal-v0`, THE SYSTEM SHALL emit a canonical moving-goal
`FieldDStar` interpolated trace artifact while preserving the distinct
moving-goal trace/report shape introduced by
`moving-goal-replanning-foundation-v0`.

R005. WHEN `field-d-star-moving-goal-v0` validates, THE SYSTEM SHALL keep the
current fixed-goal `FieldDStar` lane explicit and usable alongside the new
moving-goal descendant surface.

R006. THIS PACK SHALL not widen the integer `GridReplanner` lane, add
mutable-start policy, introduce partial-path or fallback returns, or bundle
broader replanning-family or practical-navmesh follow-on work.
