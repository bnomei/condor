# Requirements -- anya-v0

## Scope

Implement the next descendant on the shared any-angle grid lane by adding
`Anya` on the existing `AnyAnglePathfinder` contract, reusing the current
any-angle benchmark pack and report shape, without broadening the movement
model, redesigning the any-angle public surface, or widening replanning
semantics for `FieldDStar`.

## Requirements

R001. WHEN `anya-v0` lands after `any-angle-grid-foundation-v0` and
`lazy-theta-star-v0`, THE SYSTEM SHALL expose `Anya` on the existing public
`AnyAnglePathfinder` contract instead of introducing a second any-angle API or
mutating the current 4-way `Pathfinder` surface.

R002. WHEN `Anya` runs on the current any-angle grid lane, THE SYSTEM SHALL
preserve geometric path legality plus exact Euclidean path-cost and explicit
no-path semantics on the current deterministic any-angle scenarios.

R003. WHEN the shared any-angle fixtures and benchmark pack run for `Anya`,
THE SYSTEM SHALL reuse the existing manifest format instead of requiring a
scenario-pack redesign for this descendant packet.

R004. WHEN benchmark/report capture runs for the descendant packet, THE SYSTEM
SHALL capture a canonical `Anya` artifact while preserving the existing
any-angle report schema.

R005. WHEN `anya-v0` validates, THE SYSTEM SHALL provide deterministic
coverage that judges `ThetaStar`, `LazyThetaStar`, and `Anya` on the same
repo-tracked any-angle scenarios and expected outcomes.

R006. THIS PACK SHALL not redesign the any-angle contract, widen the movement
model, implement `FieldDStar`, or introduce weighted / interpolated any-angle
semantics.
