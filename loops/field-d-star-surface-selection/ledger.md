# Loop Ledger -- field-d-star-surface-selection

Meta:
- Loop: field-d-star-surface-selection -- bounded widening selection before
  `field-d-star-v0`
- Kind: explore
- Status: completed
- Mutable surfaces:
  - `loops/field-d-star-surface-selection/`
  - `specs/index.md` (emit-spec only)
  - `specs/_handoff.md`
  - `loops/_handoff.md`
  - `docs/grand-plan-v1.md` (emit-spec + rerank-change only)
  - `specs/` (exactly one new `specs/<id>/` on emit-spec)
- Resource locks:
  - none

## Current baseline

- `field-d-star-v0` remains deferred because the current replanning lane is
  still integer-grid and integer-cost.
- `dynamic-replanning-foundation-v0` and `d-star-lite-v0` already prove the
  lane has reusable stateful replanning, deterministic traces, and canonical
  report capture on the integer surface.
- Allowed comparison is restricted to one bounded float/interpolated replanning
  surface packet before any direct `FieldDStar` implementation.

## Best known result

- `C001` emitted `specs/interpolated-replanning-foundation-v0/`.

## Latest cycle result

- `C001` completed with `emit-spec`.
- Selected one concrete widening packet: dedicated interpolated replanning
  foundation on a sibling float-cost surface.

## Active hypothesis

- A bounded interpolated replanning foundation packet outranks direct
  `field-d-star-v0` because the repo already knows how to host separate
  float-cost lanes and the current replanning contract is still integer-only.

## In Flight

- None.

## Blocked

- None.

## Next cycle

- No additional cycle required in this loop.
- Recommended next action: reserve
  `specs/interpolated-replanning-foundation-v0/tasks.md` `T001`.

## Spec candidates

- Selected:
  - `interpolated-replanning-foundation-v0`
- Deferred nearest alternatives:
  - direct `field-d-star-v0`
  - moving-goal replanning variants
  - partial-path or fallback policy variants
  - broad replanning family rebundling

## Notes

- Comparison stayed constrained to one pre-`FieldDStar` widening packet on top
  of the landed replanning lane and the repo's existing float-cost precedents.
