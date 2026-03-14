# Requirements -- dynamic-replanning-foundation-v0

## Scope

Open the dynamic grid replanning lane with a stateful incremental-search
contract, starter update-trace fixtures, and `LifelongPlanningAStar` as the
first concrete implementation. This packet must not overload the current
stateless one-shot `Pathfinder` trait and must not yet implement `DStarLite`
or `FieldDStar`.

## Requirements

R001. WHEN `dynamic-replanning-foundation-v0` lands, THE SYSTEM SHALL add a
stateful public replanning contract for grid updates and repeated replans
instead of forcing incremental search through the current one-shot
`Pathfinder` surface.

R002. WHEN `LifelongPlanningAStar` runs on the new contract, THE SYSTEM SHALL
reuse prior search state across declared grid updates and preserve exact path
cost semantics on the current integer grid model.

R003. WHEN this packet validates, THE SYSTEM SHALL add deterministic update
trace fixtures that describe an initial query plus later walkability or cost
changes and the expected replan outcomes.

R004. WHEN benchmark/report capture runs for the replanning lane, THE SYSTEM
SHALL represent cold-start and repair timings as update traces instead of
reusing the current one-request-per-scenario report flow.

R005. WHEN later dynamic descendants land, THE SYSTEM SHALL allow `DStarLite`
to reuse the same stateful contract without another fixture/report redesign.

R006. THIS PACK SHALL not implement `DStarLite`, `FieldDStar`, interpolated
headings, or partial-path returns.

