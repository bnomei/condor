# Loop Charter -- fallback-return-surface-selection

## Purpose

Define one honest bounded fallback replanning return-surface packet on the
interpolated replanning lane after the shared partial-path surface and its
first direct `FieldDStar` descendant have landed.

## Scope

- Mutable surfaces:
  - `docs/`
  - `specs/`
  - `loops/fallback-return-surface-selection/`
- Read-only grounding:
  - `src/replanning.rs`
  - `examples/capture_replan_report.rs`
  - `specs/partial-path-replanning-foundation-v0/`
  - `specs/field-d-star-partial-path-v0/`
  - `loops/grand-plan-integration/`

## Entry conditions

- `partial-path-replanning-foundation-v0` is landed.
- `field-d-star-partial-path-v0` is landed.
- `grand-plan-integration/C017` is parked because fallback still needs one
  narrower packet boundary.

## Success condition

Exactly one fallback packet boundary is either:

- emitted as one honest bounded spec, or
- kept blocked with the unresolved boundary made explicit.

## Guardrails

- Prefer the smallest reuse-first fallback slice that fits the landed
  fixed-goal and mutable-goal interpolated replanning surfaces.
- Do not rebundle fallback with partial-path unless repo evidence forces it.
- Do not implement code in this loop.
- Keep practical-navmesh out of scope here.
