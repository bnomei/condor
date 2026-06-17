# Requirements -- moving-goal-replanning-foundation-v0

## Scope

Introduce the explicit mutable-goal replanning surface required before any
moving-goal interpolated descendant can land honestly after
`field-d-star-v0`. This packet widens the landed interpolated replanning lane
with goal-update semantics and deterministic moving-goal trace/report support;
it does not implement moving-goal `FieldDStar` itself.

## Requirements

R001. WHEN `moving-goal-replanning-foundation-v0` lands, THE SYSTEM SHALL add
an explicit mutable-goal operation on the interpolated replanning contract
instead of forcing moving-goal descendants to encode goal changes through
re-initialization or private side channels.

R002. WHEN a goal changes after an interpolated replanner is initialized, THE
SYSTEM SHALL represent that change as a first-class contract event distinct
from cell or cost updates while preserving the current fixed-start/fixed-goal
initialization flow.

R003. WHEN deterministic validation runs for the moving-goal interpolated
lane, THE SYSTEM SHALL provide repo-tracked traces that express one initial
query, later goal changes, and expected found, no-path, or invalid-goal
outcomes on small hand-auditable grids.

R004. WHEN capture/reporting runs for the moving-goal interpolated lane, THE
SYSTEM SHALL use a distinct moving-goal trace/report surface, or an explicitly
surface-tagged equivalent, without mutating the current fixed-goal
interpolated trace semantics implicitly.

R005. WHEN later descendants land, THE SYSTEM SHALL allow a moving-goal
`FieldDStar` packet to reuse the explicit mutable-goal surface without another
request/result-path redesign.

R006. IF a later goal update is invalid or disconnects the query, THEN THE
SYSTEM SHALL define those outcomes explicitly for the moving-goal
interpolated lane instead of relying on implication from the current fixed-
goal contract.

R007. THIS PACK SHALL not implement moving-goal `FieldDStar`, mutable-start
policy, partial-path or fallback returns, or broader replanning-family
rebundling.
