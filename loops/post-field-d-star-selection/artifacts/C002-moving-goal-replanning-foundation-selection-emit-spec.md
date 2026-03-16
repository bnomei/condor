# post-field-d-star-selection -- C002 emit-spec

## Outcome

- Reopened the parked post-`FieldDStar` replanning branch.
- Emitted `specs/moving-goal-replanning-foundation-v0/`.

## Why this packet is now honest

- `src/replanning.rs` now exposes the exact blocker on the landed
  interpolated lane: `InterpolatedGridReplanner` has `initialize`,
  `update_cell`, `update_cost`, and `replan`, but no goal-update operation.
- That makes the moving-goal branch narrower than the other remaining
  follow-ons.
- Partial-path or fallback work still needs a broader return-surface decision.
- Broad replanning rebundling is still family-level rather than one bounded
  packet.

## Packet boundary

- Add explicit mutable-goal semantics on the interpolated replanning lane.
- Add deterministic moving-goal trace/report substrate on that same lane.
- Preserve fixed-goal coexistence on the current landed interpolated surface.

## Deferred after this cycle

- direct moving-goal `FieldDStar`
- mutable-start policy
- partial-path or fallback return surfaces
- broad replanning rebundling

## Next action

- Reserve `specs/moving-goal-replanning-foundation-v0/tasks.md` `T001`.
