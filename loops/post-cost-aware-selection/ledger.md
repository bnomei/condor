# Loop Ledger -- post-cost-aware-selection

Meta:
- Loop: post-cost-aware-selection -- post-`tra-star-waypoint-database-cost-aware-eviction-v0` practical-navmesh descendant narrowing
- Kind: explore
- Status: completed
- Mutable surfaces:
  - `loops/post-cost-aware-selection/`
  - `specs/index.md` (emit-spec only)
  - `specs/_handoff.md`
  - `loops/_handoff.md`
  - `docs/grand-plan-v1.md` (emit-spec + rerank-change only)
  - `specs/` (exactly one new `specs/<id>/` on emit-spec)
- Resource locks:
  - none

## Current baseline

- `tra-star-waypoint-database-cost-aware-eviction-v0` is landed.
- `grand-plan-integration/C010` is blocked on one unresolved post-cost-aware
  practical-navmesh descendant selection gap.
- Allowed comparison is restricted to reuse-first practical-navmesh variants.

## Best known result

- `C004` completed with `emit-spec` and emitted
  `tra-star-waypoint-database-fixed-admission-threshold-v0`.

## Latest cycle result

- `C004` completed with `emit-spec`.
- Emitted spec:
  `specs/tra-star-waypoint-database-fixed-admission-threshold-v0/`.
- Smallest honest next move after this control-plane step: implement the
  emitted packet and rerun `grand-plan-integration` from the new baseline.

## Active hypothesis

- The smallest honest post-cost-aware packet should be one fixed admission
  threshold on the landed segmented cost-aware cache shape, because the repo
  already exposes one deterministic cost signal and the fixture pack
  distinguishes `2.0` versus `3.0` portal widths without requiring another
  public-surface change.

## In Flight

- None.

## Blocked

- None.

## Next cycle

- No additional selection cycle is needed from this baseline.
- Recommended next action: rerun `grand-plan-integration` after
  `tra-star-waypoint-database-fixed-admission-threshold-v0` lands.

## Spec candidates

- Selected:
  - `tra-star-waypoint-database-fixed-admission-threshold-v0`
- Deferred nearest alternatives:
  - alternate admission/retention waypoint-policy families beyond one fixed
    threshold packet
  - broader scored/cost-aware policy families beyond the landed fixed formula
  - broader multi-tier waypoint-policy families beyond bounded descendants
  - hybrid waypoint-plus-bundle packets
  - mesh-repartitioning substrate work

## Notes

- Comparison stayed constrained to reuse-first practical-navmesh descendants on
  landed prepared substrate and current navmesh preprocess/query benchmark-
  report surfaces.
- Emitting another spec from this baseline would require inventing a concrete
  descendant name beyond repository evidence.

## 2026-03-16 — C002 blocked

- `C002` completed with `blocked`; no spec emitted.
- Sharpened reason:
  - the landed cost-aware eviction packet already contains the only obvious
    reuse-first combination of segmented tiers plus one fixed cost-aware
    eviction formula
  - the remaining practical-navmesh choices are still broader policy-family
    decisions rather than one concrete descendant name supported by repo
    evidence
- Smallest honest next move: keep the practical-navmesh lane parked until one
  concrete post-cost-aware policy slice is documented strongly enough to emit
  without guessing.

## 2026-03-16 — C003 blocked

- `C003` completed with `blocked`; no spec emitted.
- Sharpened reason:
  - the remaining practical-navmesh branch is now explicit about the next
    decision surface: admission/retention policy on top of the landed
    segmented-plus-scored cache shape
  - the repo still does not document one concrete admission/retention
    descendant name, threshold, or invariant boundary strongly enough to emit
    without guessing
  - alternate scoring formulas and broader multi-tier structure remain
    co-equal family-level alternatives rather than a smaller implementation-
    ready packet
- Smallest honest next move: keep the practical-navmesh lane parked until one
  concrete post-cost-aware admission/retention slice is documented strongly
  enough to emit without guessing.

## 2026-03-16 — C004 emit-spec

- `C004` completed with `emit-spec`.
- Selected descendant:
  - `tra-star-waypoint-database-fixed-admission-threshold-v0`
- Why this boundary is honest now:
  - the user-selected decision boundary constrains the remaining practical-
    navmesh ambiguity to one fixed admission slice rather than reopening the
    broader family question
  - the landed cost-aware packet already provides the segmented cache shape and
    deterministic cost signal needed for one admission-only refinement
  - the repo fixture packs distinguish `2.0`-length and `3.0`-length portal
    segments, so a fixed `2.5` threshold is concrete and testable on current
    surfaces
- Smallest honest next move: implement
  `specs/tra-star-waypoint-database-fixed-admission-threshold-v0/` `T001`.
