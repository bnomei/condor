# Requirements -- d-star-lite-v0

## Scope

Implement the first descendant on the shared dynamic replanning lane by adding
`DStarLite` on the existing stateful grid replanning contract, reusing the
current deterministic update-trace pack and cold-start-versus-repair report
shape, without broadening the movement model, redesigning the trace schema, or
implementing `FieldDStar`.

## Requirements

R001. WHEN `d-star-lite-v0` lands after
`dynamic-replanning-foundation-v0`, THE SYSTEM SHALL expose `DStarLite` on the
existing public `GridReplanner` contract instead of introducing a second
replanning API or modifying the one-shot `Pathfinder` trait.

R002. WHEN `DStarLite` runs on the current integer 4-way grid model, THE
SYSTEM SHALL preserve exact path-cost semantics and explicit no-path behavior
across the shared update-trace pack.

R003. WHEN the shared replanning fixtures run for `DStarLite`, THE SYSTEM
SHALL reuse the existing update-trace manifest format instead of requiring a
fixture redesign for the first descendant packet.

R004. WHEN replanning report capture runs for the descendant packet, THE
SYSTEM SHALL capture a canonical `DStarLite` artifact while preserving the
existing cold-start-versus-repair trace shape.

R005. WHEN `d-star-lite-v0` validates, THE SYSTEM SHALL provide deterministic
trace-pack coverage that judges `DStarLite` and `LifelongPlanningAStar` on the
same repo-tracked update traces and expected outcomes.

R006. THIS PACK SHALL not implement `FieldDStar`, interpolated or any-angle
movement, moving-goal policy, partial-path returns, or a replanning report
schema rewrite.
