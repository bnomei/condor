# Loop Ledger -- partial-path-return-surface-selection

Meta:
- Loop: partial-path-return-surface-selection -- define one bounded
  partial-path or fallback replanning return-surface packet
- Kind: explore
- Status: completed
- Mutable surfaces:
  - `docs/`
  - `specs/`
  - `loops/partial-path-return-surface-selection/`
- Resource locks:
  - none

## Current baseline

- `field-d-star-v0` is landed on the interpolated replanning lane.
- `moving-goal-replanning-foundation-v0` is landed as the explicit mutable-goal
  widening beside the fixed-goal interpolated lane.
- `field-d-star-moving-goal-v0` is landed on the mutable-goal interpolated
  lane.
- `grand-plan-integration/C015` forced the branch choice and kept
  partial-path or fallback replanning ahead of post-cost-aware
  practical-navmesh, but still blocked because no concrete packet boundary was
  documented.

## Best known result

- `C002` completed with `emit-spec` and emitted
  `partial-path-replanning-foundation-v0`.

## Latest cycle result

- `C002` completed with `emit-spec`.
- Emitted spec: `partial-path-replanning-foundation-v0`.
- Selected one bounded packet boundary: shared partial-path result semantics
  plus one deterministic reusable helper on the interpolated lane, while
  keeping fallback deferred.

## Active hypothesis

- The narrowest honest packet is partial-path alone, not fallback, because the
  repo already supports one shared interpolated result surface and one shared
  moving-goal sibling lane, but does not yet support a broader fallback
  semantics decision.

## In Flight

- None.

## Blocked

- None.

## Next cycle

- No immediate loop cycle is required.
- The emitted packet is now landed, so future replanning follow-ons return to
  `grand-plan-integration/`.

## Spec candidates

- Selected:
  - `partial-path-replanning-foundation-v0`
- Deferred nearest alternative:
  - fallback return-surface work

## Notes

- This loop exists because `grand-plan-integration/C015` proved that the
  replanning branch outranks post-cost-aware practical-navmesh, but still does
  not expose a bounded packet boundary by itself.
- The emitted packet is intentionally a foundation packet, not direct
  descendant behavior: the repo needs one shared partial-path result/helper
  surface before any direct partial-path `FieldDStar` packet can land honestly.

## 2026-03-16 — C002 emit-spec

- `C002` completed with `emit-spec`.
- Selected packet: `partial-path-replanning-foundation-v0`.
- Why selected:
  - partial-path is narrower than fallback
  - one shared result/helper surface fits both fixed-goal and mutable-goal
    interpolated lanes
  - the packet reuses the existing interpolated capture/report family instead
    of forcing a broader fallback redesign
