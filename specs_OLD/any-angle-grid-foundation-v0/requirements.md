# Requirements -- any-angle-grid-foundation-v0

## Scope

Open the any-angle grid lane behind a dedicated public contract and a first
`ThetaStar` implementation. This packet must not mutate the existing 4-way
grid `Pathfinder` trait or force the current cardinal-grid validators to accept
non-cardinal paths. It should define the reusable contract that later
`LazyThetaStar` and `Anya` packets can share.

## Requirements

R001. WHEN `any-angle-grid-foundation-v0` lands, THE SYSTEM SHALL add a
dedicated any-angle grid request/result/path contract with float-cost path
semantics instead of widening the current integer-cost 4-way `Pathfinder`
surface in place.

R002. WHEN `ThetaStar` runs on the any-angle grid contract, THE SYSTEM SHALL
use line-of-sight parent relaxation on an octile/no-corner-cut grid movement
model instead of constraining the returned path to cardinal cell steps.

R003. WHEN the any-angle lane validates, THE SYSTEM SHALL provide deterministic
fixture coverage that checks geometric path legality and exact cost on small
hand-auditable any-angle scenes.

R004. WHEN benchmark capture/reporting runs for the any-angle lane, THE SYSTEM
SHALL represent the movement model explicitly as an any-angle / octile-style
grid pack instead of reusing the current 4-way scenario-pack contract.

R005. WHEN later any-angle descendants land, THE SYSTEM SHALL allow
`LazyThetaStar` and `Anya` to reuse the same public contract without another
result-shape redesign.

R006. THIS PACK SHALL not change the current 4-way path validators, implement
`LazyThetaStar`, implement `Anya`, or introduce `FieldDStar`.

