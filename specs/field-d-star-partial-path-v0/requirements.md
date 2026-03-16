# Requirements -- field-d-star-partial-path-v0

## Context

`partial-path-replanning-foundation-v0` is now landed on the interpolated
replanning lane. The shared result surface, deterministic helper, trace pack,
and capture/report substrate for partial-path behavior now exist.

This packet lands the first direct descendant that reuses that shared
partial-path surface on `FieldDStar` without broadening into fallback
semantics.

## Requirements

R001. WHEN `field-d-star-partial-path-v0` lands, THE SYSTEM SHALL expose
partial-path `FieldDStar` behavior on the landed interpolated replanning
surface instead of redefining the partial-path contract again.

R002. WHEN the fixed-goal or mutable-goal interpolated `FieldDStar` lane loses
full goal reachability but still has a valid start, THE SYSTEM SHALL return the
shared `PartialPath` result surface rather than `NoPath`.

R003. WHEN deterministic validation runs for this packet, THE SYSTEM SHALL
reuse the landed partial-path trace pack instead of introducing another packet
format.

R004. WHEN replanning capture/reporting runs for `field-d-star-partial-path-v0`,
THE SYSTEM SHALL emit one canonical descendant artifact on the existing
interpolated report shape.

R005. THIS PACK SHALL preserve the current `Found`, `InvalidStart`,
`InvalidGoal`, fixed-goal coexistence, and mutable-goal coexistence semantics
explicitly alongside the new partial-path descendant behavior.

R006. THIS PACK SHALL not add fallback semantics, mutable-start policy, another
interpolated return-surface redesign, or any widening of the integer
replanning lane.
