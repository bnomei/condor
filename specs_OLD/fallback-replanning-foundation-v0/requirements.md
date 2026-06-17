# Requirements -- fallback-replanning-foundation-v0

## Context

`partial-path-replanning-foundation-v0` and `field-d-star-partial-path-v0`
are now landed on the interpolated replanning lane. Multi-point unreachable
progress already has an explicit shared surface and first direct descendant.

The remaining unresolved replanning branch is fallback. The smallest reuse-
first slice is explicit degenerate start-only fallback semantics on the landed
interpolated surface rather than another descendant or a broader return-
surface redesign.

## Requirements

R001. WHEN `fallback-replanning-foundation-v0` lands, THE SYSTEM SHALL add an
explicit `Fallback` outcome to the public interpolated replanning result
surface so both the fixed-goal and mutable-goal lanes can reuse one degenerate
path-bearing fallback result without widening the integer `GridReplanner`
lane.

R002. WHEN the interpolated replanning lane needs a fallback because the goal
is unreachable but the best reachable witness is only the request start point,
THE SYSTEM SHALL expose one deterministic reusable helper that selects that
fallback path on the landed interpolated surface instead of rebundling
fallback with partial-path semantics.

R003. WHEN deterministic validation runs for this packet, THE SYSTEM SHALL
cover both fixed-goal and mutable-goal fallback traces on one dedicated
interpolated fallback trace pack.

R004. WHEN replanning capture/reporting runs for this packet, THE SYSTEM SHALL
emit one canonical fallback foundation artifact on the existing interpolated
report shape with the new expected-kind semantics.

R005. WHERE fixed-goal or mutable-goal interpolated replanning still reaches
the full goal, still makes multi-point partial progress, or remains invalid,
THE SYSTEM SHALL preserve the current `Found`, `PartialPath`, `NoPath`,
`InvalidStart`, and `InvalidGoal` semantics explicitly alongside the new
fallback outcome.

R006. THIS PACK SHALL not add direct `FieldDStar` fallback behavior,
mutable-start policy, fallback-plus-partial rebundling, another sibling
capture/report family, or any widening of the integer replanning lane.
