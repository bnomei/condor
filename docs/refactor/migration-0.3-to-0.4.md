# 0.3 -> 0.4 migration surface (workspace boundary rollout)

This guide tracks the migration boundary that landed so far while preserving the existing `condor` facade API.

## What changed

- New workspace domain crates:
  - `crates/core` (`condor-pathfinding-core`)
  - `crates/geometry` (`condor-pathfinding-geometry`)
  - `crates/grid` (`condor-pathfinding-grid`)
  - `crates/navmesh` (`condor-pathfinding-navmesh`)
- Root integration-target ownership was narrowed:
  - `condor-pathfinding-grid` now owns: `grid_core`, `grid_preprocessing`, `any_angle`, `replanning`, `mapf`
  - `condor-pathfinding-geometry` now owns: `continuous`
  - `condor-pathfinding-navmesh` now owns: `navmesh`
  - root `condor-pathfinding` keeps: `benchmark_metadata`, `product_surface`, `story`
- Core geometry and grid implementation files were relocated under domain crates and wired back through root `#[path = ...]` compatibility modules.

## What did not change

- Consumer imports through `condor` remain supported.
- Existing lane behavior and checked-in artifacts remain the validation baseline.

## Validation command routing

- `just test-fast continuous` routes to `-p condor-geometry --test continuous`
- `just test-fast navmesh` routes to `-p condor-navmesh --test navmesh`
- `just test-fast grid_core|grid_preprocessing|any_angle|replanning|mapf` routes to `-p condor-grid --test <target>`
- `just test-any-angle-case` and `just test-oracle` route to `-p condor-grid --test any_angle ...`

## Remaining boundary work

- Convert domain crates from compatibility wrappers to primary implementation owners without root-to-domain cycles.
- Finish root reduction to a pure facade/re-export package.
- Finalize packaging/docs/release gates for the 0.4 boundary.
