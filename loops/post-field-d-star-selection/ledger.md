# Loop Ledger -- post-field-d-star-selection

Meta:
- Loop: post-field-d-star-selection -- narrow one concrete replanning follow-on
  after `field-d-star-v0`
- Kind: explore
- Status: completed
- Mutable surfaces:
  - `docs/`
  - `specs/`
  - `loops/post-field-d-star-selection/`
- Resource locks:
  - none

## Current baseline

- `field-d-star-v0` is landed on the interpolated replanning lane.
- `src/replanning.rs` now makes the smallest remaining blocker explicit:
  `InterpolatedGridReplanner` supports `initialize`, `update_cell`,
  `update_cost`, and `replan`, but exposes no goal-update operation on the
  landed interpolated lane.
- The remaining replanning follow-ons are moving-goal variants,
  partial-path/fallback variants, and broader rebundling, but only the
  moving-goal branch now has one concrete foundation packet shape.

## Best known result

- `C002` emitted `specs/moving-goal-replanning-foundation-v0/`.

## Latest cycle result

- `C002` completed with `emit-spec`.
- Selected one bounded blocker-breaking packet: explicit goal-update semantics
  plus deterministic moving-goal trace/report substrate on the interpolated
  replanning lane.

## Active hypothesis

- A bounded moving-goal foundation packet now outranks partial-path/fallback
  and broad rebundling because the landed interpolated contract already
  exposes the exact missing surface: mutable-goal semantics.

## In Flight

- None.

## Blocked

- None.

## Next cycle

- No immediate loop cycle is required.
- Recommended next action: reserve
  `specs/moving-goal-replanning-foundation-v0/tasks.md` `T001`.

## Spec candidates

- Selected:
  - `moving-goal-replanning-foundation-v0`
- Deferred nearest alternatives:
  - moving-goal `FieldDStar` descendant work
  - partial-path or fallback replanning variants
  - broader replanning rebundling

## Notes

- This loop stayed on the same post-`FieldDStar` branch instead of opening a
  sibling selection loop because the new evidence narrows the previously broad
  moving-goal bucket in place.
- The emitted packet is intentionally a foundation packet, not direct
  `FieldDStar`: the repo still needs the goal-update contract before any
  moving-goal descendant can land honestly.
