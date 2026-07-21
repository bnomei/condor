# Lane Documentation Surface

This directory is the canonical planning surface for solver lanes.

## Lanes

- `static-unweighted-grid` (historical minimum package)
- `weighted-grid` (historical minimum package)
- `dynamic-grid-replanning` (active promotion package)
- `any-angle-grid` (active promotion package)
- `exact-polygonal-scene` (historical minimum package)
- `repeated-polygonal-fixed-source` (historical minimum package)
- `exact-navmesh-routing` (active promotion package)
- `interpolated-dynamic-replanning` (active promotion package)

## Package policy

- Active lanes include `lane.toml`, candidate docs, evidence references, and
  promotion logs.
- Solved/frozen lanes keep the historical minimum (`README.md` + `lane.md` plus
  retained failed-attempt records where relevant).

## Paired implementation stubs

To make next implementation steps explicit, rough co-located source stubs live
in:

- `docs/lanes/implementation-stub-map.md`

This maps each lane/candidate to the next file to flesh out.
