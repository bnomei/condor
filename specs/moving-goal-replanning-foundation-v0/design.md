# Design -- moving-goal-replanning-foundation-v0

## Summary

`field-d-star-v0` is landed, but the next honest moving-goal work is still
blocked by one missing surface in `src/replanning.rs`:

- the landed `InterpolatedGridReplanner` trait exposes `initialize`,
  `update_cell`, `update_cost`, and `replan`
- the current interpolated request/result lane assumes a fixed goal from
  initialization through all later replans
- no explicit goal-update operation exists on the interpolated replanning
  contract

That makes direct moving-goal `FieldDStar` work premature. The blocker is now
concrete and bounded: the repo needs a reusable mutable-goal foundation packet
on the interpolated replanning lane.

## Why this packet now

- `post-field-d-star-selection/C001` originally blocked because the remaining
  branch was still described only as moving-goal, partial-path/fallback, and
  rebundling families.
- The landed interpolated replanning contract now makes the moving-goal gap
  explicit enough to emit without guessing at a full descendant.
- Partial-path or fallback still needs a broader return-surface decision than
  one bounded foundation packet.
- Broad replanning rebundling is still a family packet rather than one
  implementation-ready slice.

## Proposed shape

- Extend the interpolated replanning contract with one explicit mutable-goal
  operation for already-initialized replanners.
- Keep goal updates distinct from map walkability/cost changes so later
  descendants do not need private policy channels.
- Add deterministic moving-goal trace fixtures on tiny hand-auditable grids.
- Extend capture/reporting so moving-goal traces can be emitted and judged
  without mutating the current fixed-goal interpolated lane implicitly.
- Defer direct algorithm work to a later moving-goal descendant packet.

## Key design choices

Widen only the interpolated replanning lane.

Why:

- the current blocker is on the landed float/interpolated contract, not on the
  integer `GridReplanner` lane
- widening the integer lane here would invent a broader cross-lane contract
  change than the current branch requires
- the post-`FieldDStar` follow-on is specifically a moving-goal interpolated
  descendant branch

Add mutable-goal semantics, not full request-motion semantics.

Why:

- moving-goal is the narrowest remaining replanning branch
- mutable-start policy would widen the packet beyond the current blocker
- the repo can defer broader request-motion policy until it becomes the
  minimum remaining gap

Reuse the current interpolated result surface if possible.

Why:

- the current result lane already distinguishes `Found`, `NoPath`,
  `InvalidStart`, and `InvalidGoal`
- partial-path or fallback work is explicitly deferred because it requires a
  broader result-shape decision
- keeping result reuse explicit keeps this packet focused on the missing goal-
  update surface

## Repo-grounded touchpoints

- `src/replanning.rs`
- `examples/capture_replan_report.rs`
- `tests/field_d_star_v0.rs`
- `specs/field-d-star-v0/design.md`
- `docs/grand-plan-v1.md`

## Deferred work

The following items remain explicitly deferred after this packet:

- direct moving-goal `FieldDStar`
- mutable-start or full request-motion policy
- partial-path or fallback result surfaces
- broad replanning-family rebundling

## Verification plan

- add deterministic moving-goal traces with explicit goal-update steps and
  expected found/no-path/invalid-goal outcomes
- verify the landed fixed-goal interpolated lane still coexists unchanged
  alongside the new mutable-goal surface
- verify capture/reporting distinguishes fixed-goal and moving-goal
  interpolated traces explicitly
