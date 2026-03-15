# Charter -- post-two-tier-lru-selection

Meta:
- Loop: post-two-tier-lru-selection -- post-`tra-star-waypoint-database-two-tier-lru-v0` practical-navmesh descendant narrowing
- Kind: explore
- Status: completed
- Depends on: `grand-plan-integration/C009`
- Mutable surfaces:
  - `loops/post-two-tier-lru-selection/`
  - `specs/index.md` (only if `emit-spec`)
  - `specs/_handoff.md`
  - `loops/_handoff.md`
  - `docs/grand-plan-v1.md` (only if `emit-spec` and ranked next move changes)
  - `specs/` (exactly one new `specs/<id>/` only on `emit-spec`)
- Fixed surfaces:
  - `src/`
  - `benches/`
  - repository history
  - external services
- Resource locks:
  - none

## Objective

Select one concrete post-`tra-star-waypoint-database-two-tier-lru-v0`
reuse-first practical-navmesh descendant that is implementation-ready now.

## Success metric

- Primary: one bounded cycle that returns exactly one of:
  - `emit-spec` with one concrete packet and delegation-ready `T001`
  - `blocked` with one concrete policy gap
- Secondary: explicit ranking among remaining reuse-first practical-navmesh
  variants only.

## Baseline

- Source: `docs/grand-plan-v1.md`, `specs/index.md`, `specs/_handoff.md`,
  `loops/_handoff.md`
- Value: `grand-plan-integration/C009` is blocked on selecting one concrete
  post-two-tier-LRU practical-navmesh descendant.

## Promotion gate

Emit one spec only if a single reuse-first descendant is bounded and does not
reopen field-d-star, cross-family bundles, or mesh-repartitioning.
