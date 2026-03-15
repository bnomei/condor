# Requirements -- interpolated-replanning-foundation-v0

## Scope

Introduce the dedicated float/interpolated replanning surface required before
`field-d-star-v0` can land honestly. This packet defines a sibling replanning
contract and deterministic interpolated trace/report substrate; it does not
implement `FieldDStar` itself.

## Requirements

R001. WHEN `interpolated-replanning-foundation-v0` lands, THE SYSTEM SHALL add
a dedicated interpolated replanning request/result/path contract with float-
cost semantics instead of widening the current integer `GridReplanner` surface
in place.

R002. WHEN the interpolated replanning contract handles queries and updates,
THE SYSTEM SHALL support continuous-valued endpoints and one deterministic
interpolated traversal-cost model on top of the existing grid walkability and
traversal-cost substrate.

R003. WHEN deterministic validation runs for the interpolated replanning lane,
THE SYSTEM SHALL provide repo-tracked update-trace fixtures that express an
initial query, later walkability or cost changes, and expected float-cost or
no-path outcomes on small hand-auditable grids.

R004. WHEN capture/reporting runs for the interpolated replanning lane, THE
SYSTEM SHALL use a distinct interpolated trace-pack/report surface, or an
explicitly surface-tagged equivalent, without mutating the current integer
trace contract.

R005. WHEN later descendants land, THE SYSTEM SHALL allow `field-d-star-v0` to
reuse the interpolated replanning surface without another request/result/path
redesign.

R006. WHEN invalid-start, invalid-goal, or no-path conditions occur, THE
SYSTEM SHALL define those outcomes explicitly for the interpolated replanning
lane instead of relying on implication from the current integer-only surface.

R007. THIS PACK SHALL not implement `FieldDStar`, moving-goal policy,
partial-path returns, broad replanning family rebundling, or changes to the
existing integer replanning lane beyond explicit coexistence.
