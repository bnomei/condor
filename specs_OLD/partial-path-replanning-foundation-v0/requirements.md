# Requirements -- partial-path-replanning-foundation-v0

## Context

`field-d-star-v0`, `moving-goal-replanning-foundation-v0`, and
`field-d-star-moving-goal-v0` are now landed on the interpolated replanning
lane. The remaining replanning branch is no longer blocked on goal updates; it
is blocked on one narrower return-surface decision.

This packet defines the smallest reuse-first partial-path slice that fits the
existing fixed-goal and mutable-goal interpolated replanning surfaces without
broadening into fallback semantics.

## Requirements

R001. WHEN `partial-path-replanning-foundation-v0` lands, THE SYSTEM SHALL add
an explicit `PartialPath` outcome to the public interpolated replanning result
surface so both the fixed-goal and mutable-goal lanes can reuse one path-
bearing partial-path result without widening the integer `GridReplanner` lane.

R002. WHEN the interpolated replanning lane needs a partial path because the
goal is unreachable but the start remains valid, THE SYSTEM SHALL expose one
deterministic reusable helper that selects the best partial path on the landed
interpolated grid surface instead of bundling fallback semantics or a direct
descendant packet.

R003. WHEN deterministic validation runs for this packet, THE SYSTEM SHALL
cover both fixed-goal and mutable-goal partial-path traces on one dedicated
interpolated partial-path trace pack.

R004. WHEN replanning capture/reporting runs for this packet, THE SYSTEM SHALL
emit one canonical partial-path foundation artifact on the existing
interpolated report shape with the new expected-kind semantics.

R005. WHERE fixed-goal or mutable-goal interpolated replanning still reaches
the full goal or remains invalid, THE SYSTEM SHALL preserve the current
`Found`, `NoPath`, `InvalidStart`, and `InvalidGoal` semantics explicitly
alongside the new partial-path outcome.

R006. THIS PACK SHALL not add fallback semantics, mutable-start policy,
descendant-specific `FieldDStar` partial-path behavior, another sibling
capture/report family, or any widening of the integer replanning lane.
