# Charter -- waypoint-database-selection

Meta:
- Loop: waypoint-database-selection -- waypoint-database policy narrowing after `tra-star-portal-transition-cache-v0`
- Kind: explore
- Status: ready
- Depends on: `prepared-navmesh-foundation-v0`, `tra-star-v0`, `tra-star-portal-transition-cache-v0`
- Mutable surfaces:
  - `loops/waypoint-database-selection/`
  - `specs/`
- Fixed surfaces:
  - `src/`
  - `benches/`
  - `examples/`
  - repository history
- Resource locks:
  - none

## Objective

- Choose one concrete waypoint-database construction/invalidation policy for
  the next reuse-first post-cache practical-navmesh descendant.

## Success metric

- Primary metric: exactly one cycle result that is either:
  - `emit-spec` with exactly one concrete practical-navmesh descendant packet,
    explicit defers, and delegation-ready `T001`; or
  - `blocked` with exactly one concrete remaining policy gap.
- Secondary metrics:
  - candidate comparison limited to waypoint-database policy variants that
    reuse landed prepared substrate and current navmesh preprocess/query
    benchmark-report surfaces
  - no reopening of cross-query cache-family bundles or mesh-repartitioning
    substrate work

## Baseline

- Source: `loops/post-tra-star-selection/` `C002`, `specs/index.md`,
  `specs/_handoff.md`, and `loops/_handoff.md`
- Value: post-cache practical-navmesh narrowing is blocked on one unresolved
  waypoint-database construction/invalidation policy gap
- Comparison rule: keep only one concrete waypoint policy packet that stays
  reuse-first on current prepared/navmesh benchmark-report surfaces

## Evaluator

- Command(s):
  - repo control-plane consistency checks
- Expected artifacts:
  - one loop record under `loops/waypoint-database-selection/`
  - at most one emitted spec under `specs/`
- Time budget: one bounded planning cycle

## Keep / Revert Rule

- Keep if:
  - one waypoint-database construction/invalidation policy is concrete enough
    for a bounded emitted packet
- Revert if:
  - the selected policy still bundles multiple incompatible waypoint variants
  - the selected policy needs new substrate/public contract changes first

## Promotion Gate

- Emit spec only when one concrete waypoint-database policy can be described as
  one bounded descendant with explicit defers and delegation-ready `T001`.

## Stop Conditions

- no single waypoint-database construction/invalidation policy clearly outranks
  nearest reuse-first alternatives
- the strongest candidate still requires reopening cache-family bundles or
  substrate-changing mesh-repartitioning work

## Emit spec if

- one concrete waypoint-database construction/invalidation policy clearly
  reuses landed `PreparedNavmesh` substrate and current navmesh
  preprocess/query benchmark-report surfaces without another control-surface
  redesign
