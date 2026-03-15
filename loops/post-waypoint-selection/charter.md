# Charter -- post-waypoint-selection

Meta:
- Loop: post-waypoint-selection -- post-`tra-star-waypoint-database-static-v0` practical-navmesh descendant narrowing
- Kind: explore
- Status: completed
- Depends on: `grand-plan-integration/C006`
- Mutable surfaces:
  - `loops/post-waypoint-selection/`
  - `specs/index.md` (only if `emit-spec`)
  - `specs/_handoff.md`
  - `loops/_handoff.md`
  - `docs/grand-plan-v1.md` (only if `emit-spec` and ranked next move changes)
  - `specs/` (exactly one new `specs/<id>/` directory only if `emit-spec`)
- Fixed surfaces:
  - `src/`
  - `benches/`
  - repository history
  - external services
- Resource locks:
  - none

## Objective

Choose one concrete post-waypoint practical-navmesh descendant that is
implementation-ready now and reuses the landed prepared substrate plus current
navmesh preprocess/query benchmark-report surfaces.

## Success metric

- Primary metric: one bounded cycle that returns exactly one of:
  - `emit-spec` with one concrete packet and delegation-ready `T001`
  - `blocked` with one concrete remaining policy gap
- Secondary metric: explicit ranking against nearest remaining reuse-first
  practical-navmesh alternatives after
  `tra-star-waypoint-database-static-v0`.

## Baseline

- Source: `docs/grand-plan-v1.md`, `specs/index.md`, `specs/_handoff.md`,
  `loops/_handoff.md`, and prior narrowing loops
- Value: `grand-plan-integration/C006` is blocked on exactly one unresolved
  post-waypoint practical-navmesh descendant selection gap
- Comparison rule: compare only reuse-first practical-navmesh variants; defer
  field-d-star, cross-family rebundling, and mesh-repartitioning

## Evaluator

- Command(s): repository control-plane consistency check
- Expected artifacts:
  - loop record under `loops/post-waypoint-selection/`
  - at most one emitted spec under `specs/`
  - handoff updates under `specs/_handoff.md` and `loops/_handoff.md`
  - `docs/grand-plan-v1.md` update only on `emit-spec`
- Time budget: one bounded cycle

## Keep / Revert Rule

- Keep if:
  - exactly one concrete reuse-first descendant outranks nearest alternatives
  - emitted packet has explicit defers and delegation-ready `T001`
- Revert if:
  - no single descendant can be selected without policy bundling
  - selected packet requires substrate changes beyond reuse-first scope

## Promotion Gate

Emit a spec only when one reuse-first practical-navmesh descendant is bounded,
implementation-ready now, and does not reopen disallowed branches.

## Stop Conditions

- nearest remaining reuse-first variants cannot be cleanly ranked
- selected candidate needs cross-query adaptive policy bundles to be coherent
- selected candidate requires mesh-repartitioning or FieldDStar widening

## Emit spec if

- one concrete post-waypoint practical-navmesh descendant can be selected with
  explicit defers and a ready `T001`
