# Charter -- field-d-star-surface-selection

Meta:
- Loop: field-d-star-surface-selection -- bounded widening selection before
  `field-d-star-v0`
- Kind: explore
- Status: completed
- Depends on: `dynamic-replanning-foundation-v0`, `d-star-lite-v0`
- Mutable surfaces:
  - `loops/field-d-star-surface-selection/`
  - `specs/`
  - `specs/index.md`
  - `specs/_handoff.md`
  - `loops/_handoff.md`
  - `docs/grand-plan-v1.md`
- Fixed surfaces:
  - `src/`
  - `tests/`
  - `examples/`
  - repository history
- Resource locks:
  - none

## Objective

- Determine whether one concrete bounded float/interpolated replanning-surface
  widening packet can now be emitted honestly before `field-d-star-v0`, and
  emit exactly one spec only if repository evidence supports a single
  delegation-ready surface packet.

## Success metric

- Primary metric: one loop result that either emits exactly one bounded
  replanning-surface spec or returns `blocked` with one unresolved narrowing
  gap.
- Secondary metrics:
  - explicit defers for `field-d-star-v0` and unrelated replanning branches
  - one delegation-ready `T001` if a spec is emitted

## Baseline

- Source: `docs/grand-plan-v1.md`, `specs/index.md`, `specs/_handoff.md`,
  `loops/_handoff.md`, `specs/dynamic-replanning-foundation-v0/`, and
  `specs/d-star-lite-v0/`
- Value: `field-d-star-v0` is still blocked because the current replanning
  lane remains integer-grid and integer-cost, while repo docs already state
  that `FieldDStar` needs a richer float/interpolated replanning surface
- Comparison rule: keep only one bounded widening packet that defines a
  reusable replanning surface; do not emit `field-d-star-v0` directly and do
  not reopen broad movement-model families

## Evaluator

- Command(s):
  - repo search and control-plane consistency checks
- Expected artifacts:
  - one loop record under `loops/field-d-star-surface-selection/`
  - at most one emitted ready spec under `specs/`
- Time budget: one bounded planning cycle

## Keep / Revert Rule

- Keep if:
  - one replanning-surface packet clearly outranks the alternatives without
    another broad family split
- Revert if:
  - the candidate still bundles surface work with the `FieldDStar` algorithm
  - the candidate requires another unresolved contract choice before it is
    delegation-ready

## Promotion Gate

- Emit a spec only when one pre-`FieldDStar` widening packet has bounded write
  scope, explicit defers, and a delegation-ready `T001`.

## Stop Conditions

- the repo evidence cannot distinguish one concrete pre-`FieldDStar` widening
  packet from the rest
- the strongest candidate still leaves multiple incompatible float/interpolated
  surfaces unresolved
- emitting a packet would require inventing a widening family beyond repo
  evidence

## Emit spec if

- one concrete sibling interpolated replanning foundation packet clearly reuses
  existing replanning and float-cost lane precedents without mutating the
  current integer replanning surface in place
