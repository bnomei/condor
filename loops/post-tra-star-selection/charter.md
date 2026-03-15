# Charter -- post-tra-star-selection

Meta:
- Loop: post-tra-star-selection -- post-`tra-star-v0` pragmatic-navmesh follow-on narrowing
- Kind: explore
- Status: ready
- Depends on: `tra-star-v0`, `anya-v0`
- Mutable surfaces:
  - `loops/post-tra-star-selection/`
  - `specs/`
- Fixed surfaces:
  - `src/`
  - `benches/`
  - `examples/`
  - repository history
- Resource locks:
  - none

## Objective

- Determine whether one concrete post-`tra-star-v0` practical-navmesh
  descendant can now be made implementation-ready sooner than reopening
  float/interpolated replanning surface work, and emit exactly one bounded spec
  only if the repo evidence clearly supports it.

## Success metric

- Primary metric: one loop result that either emits exactly one concrete
  practical-navmesh follow-on packet or returns `blocked` with one unresolved
  narrowing gap.
- Secondary metrics:
  - explicit defers for `field-d-star-v0` and broader family rebundling
  - one delegation-ready `T001` if a spec is emitted

## Baseline

- Source: `docs/grand-plan-v1.md`, `specs/index.md`, `specs/_handoff.md`, and
  `loops/_handoff.md`
- Value: `field-d-star-v0` is still surface-blocked, while the practical-navmesh
  lane has landed `channel-search-v0`, `ta-star-v0`,
  `prepared-navmesh-foundation-v0`, and `tra-star-v0` but no next bounded
  follow-on packet
- Comparison rule: keep only a packet that picks one concrete descendant rather
  than reopening family rebundling

## Evaluator

- Command(s):
  - repo search and control-plane consistency checks
- Expected artifacts:
  - one loop record under `loops/post-tra-star-selection/`
  - at most one emitted ready spec under `specs/`
- Time budget: one bounded planning cycle

## Keep / Revert Rule

- Keep if:
  - one practical-navmesh descendant clearly outranks the other follow-on
    options without another public-surface redesign
- Revert if:
  - the candidate still bundles multiple family branches
  - the candidate needs another substrate packet before it is honest

## Promotion Gate

- Emit a spec only when one post-`tra-star-v0` descendant has bounded write
  scope, explicit defers, and a delegation-ready `T001`.

## Stop Conditions

- the repo evidence cannot distinguish one concrete post-`tra-star-v0`
  descendant from the rest
- the strongest candidate still needs another substrate or contract packet
- reopening `field-d-star-v0` becomes smaller than any practical-navmesh
  follow-on after all

## Emit spec if

- one concrete post-`tra-star-v0` practical-navmesh descendant clearly reuses
  the landed prepared substrate and current benchmark/report surfaces without
  another public contract change
