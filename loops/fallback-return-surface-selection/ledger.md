# Loop Ledger -- fallback-return-surface-selection

Meta:
- Loop: fallback-return-surface-selection -- define one bounded fallback
  replanning return-surface packet
- Kind: explore
- Status: completed
- Mutable surfaces:
  - `docs/`
  - `specs/`
  - `loops/fallback-return-surface-selection/`
- Resource locks:
  - none

## Current baseline

- `partial-path-replanning-foundation-v0` is landed as the shared partial-path
  result/helper substrate on the interpolated replanning lane.
- `field-d-star-partial-path-v0` is landed as the first direct partial-path
  descendant on that lane.
- `grand-plan-integration/C017` kept the repo parked because fallback still
  lacked one concrete bounded packet boundary while practical-navmesh stayed
  family-level.

## Best known result

- `C001` completed with `emit-spec` and emitted
  `fallback-replanning-foundation-v0`.

## Latest cycle result

- `C001` completed with `emit-spec`.
- Emitted spec: `fallback-replanning-foundation-v0`.
- Selected one bounded packet boundary: explicit degenerate start-only
  fallback semantics on the interpolated lane, while keeping direct
  descendant behavior deferred.

## Active hypothesis

- The narrowest honest fallback packet is a shared foundation packet, not a
  direct descendant, because the remaining unresolved ambiguity is the
  degenerate start-only unreachable witness on the landed interpolated
  return surface.

## In Flight

- None.

## Blocked

- None.

## Next cycle

- No immediate loop cycle is required.
- The emitted packet is now landed, so future follow-ons return to
  `grand-plan-integration/`.

## Spec candidates

- Selected:
  - `fallback-replanning-foundation-v0`
- Deferred nearest alternative:
  - direct fallback `FieldDStar`

## Notes

- This loop exists because `grand-plan-integration/C017` proved that fallback
  now leads the replanning branch, but still had no concrete bounded packet.
- The emitted packet is intentionally a foundation packet: the repo needs one
  explicit fallback result/helper/trace substrate before any direct fallback
  descendant can land honestly.

## 2026-03-16 — C001 emit-spec

- `C001` completed with `emit-spec`.
- Selected packet: `fallback-replanning-foundation-v0`.
- Why selected:
  - fallback can now narrow to the degenerate start-only unreachable witness
    on the landed interpolated lane
  - that split reuses the landed fixed-goal and mutable-goal surfaces instead
    of reopening a broader return-contract redesign
  - a direct descendant remains a later packet because the shared fallback
    surface must land first
