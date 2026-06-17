# Requirements -- field-d-star-fallback-v0

## Context

`fallback-replanning-foundation-v0` is now landed on the interpolated
replanning lane. The shared fallback result surface, deterministic helper,
trace pack, and capture/report substrate for degenerate unreachable fallback
behavior now exist.

This packet lands the first direct descendant that reuses that shared fallback
surface on `FieldDStar` without broadening into mutable-start policy,
partial-path rebundling, or a new return-surface redesign.

## Requirements

R001. WHEN `field-d-star-fallback-v0` lands, THE SYSTEM SHALL expose fallback
`FieldDStar` behavior on the landed interpolated replanning surface instead of
redefining the fallback contract again.

R002. WHEN the fixed-goal or mutable-goal interpolated `FieldDStar` lane loses
full goal reachability and only the degenerate start-only fallback witness
remains, THE SYSTEM SHALL return the shared `Fallback` result surface rather
than `PartialPath` or `NoPath`.

R003. WHEN deterministic validation runs for this packet, THE SYSTEM SHALL
reuse the landed fallback trace pack instead of introducing another packet
format.

R004. WHEN replanning capture/reporting runs for `field-d-star-fallback-v0`,
THE SYSTEM SHALL emit one canonical descendant artifact on the existing
interpolated report shape.

R005. THIS PACK SHALL preserve the current `Found`, `PartialPath`,
`InvalidStart`, `InvalidGoal`, fixed-goal coexistence, and mutable-goal
coexistence semantics explicitly alongside the new fallback descendant
behavior.

R006. THIS PACK SHALL not add mutable-start policy, fallback-plus-partial
rebundling, another interpolated return-surface redesign, or any widening of
the integer replanning lane.
