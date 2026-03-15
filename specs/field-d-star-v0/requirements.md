# Requirements -- field-d-star-v0

## Scope

Implement the first descendant on the shared interpolated dynamic replanning
lane by adding `FieldDStar` on the existing public interpolated replanning
contract, reusing the distinct interpolated trace/report surface and
continuous-endpoint float-cost model, without redesigning that contract,
reopening the integer replanning lane, or bundling moving-goal variants.

## Requirements

R001. WHEN `field-d-star-v0` lands after
`interpolated-replanning-foundation-v0`, THE SYSTEM SHALL expose `FieldDStar`
on the existing public interpolated replanning contract instead of widening
the integer `GridReplanner` lane or redesigning the interpolated
request/result/path surface again.

R002. WHEN `FieldDStar` runs on the current interpolated grid model, THE
SYSTEM SHALL preserve explicit invalid-start, invalid-goal, and no-path
outcomes together with deterministic float-cost semantics on the current
continuous-endpoint traversal-cost model.

R003. WHEN deterministic validation runs for `FieldDStar`, THE SYSTEM SHALL
reuse the existing interpolated replanning trace-pack format instead of
requiring a second fixture redesign after the foundation packet.

R004. WHEN replanning capture/reporting runs for `field-d-star-v0`, THE
SYSTEM SHALL emit a canonical `FieldDStar` interpolated trace artifact while
preserving the distinct interpolated trace/report shape introduced by
`interpolated-replanning-foundation-v0`.

R005. WHEN `field-d-star-v0` validates, THE SYSTEM SHALL provide deterministic
trace-pack coverage that judges `FieldDStar` on the same repo-tracked
interpolated update traces and expected outcomes already used to validate the
foundation packet.

R006. THIS PACK SHALL not redesign the interpolated replanning contract again,
mutate the current integer replanning lane beyond explicit coexistence,
introduce multiple competing interpolated cost models, or implement moving-
goal policy, partial-path returns, or broader replanning family rebundling.
