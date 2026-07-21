# SOL to Lanes Migration Map

This file maps retired `docs/sol/*` sources into the new lane/promotion system.

## Mapping

- `docs/sol/README.md`
  - `docs/lanes/README.md`
  - `docs/promotion/README.md`
- `docs/sol/static-unweighted-grid.md`
  - `docs/lanes/static-unweighted-grid/lane.md`
- `docs/sol/weighted-grid.md`
  - `docs/lanes/weighted-grid/lane.md`
- `docs/sol/dynamic-grid-replanning.md`
  - `docs/lanes/dynamic-grid-replanning/lane.md`
  - `docs/lanes/dynamic-grid-replanning/lane.toml`
  - `docs/lanes/dynamic-grid-replanning/candidates/C001-exact-integer-core.md`
- `docs/sol/any-angle-grid.md`
  - `docs/lanes/any-angle-grid/lane.md`
  - `docs/lanes/any-angle-grid/lane.toml`
  - `docs/lanes/any-angle-grid/candidates/C000-corner-oracle.md`
  - `docs/lanes/any-angle-grid/candidates/C001-row-interval-search.md`
- `docs/sol/exact-polygonal-scene.md`
  - `docs/lanes/exact-polygonal-scene/lane.md`
- `docs/sol/repeated-polygonal-fixed-source.md`
  - `docs/lanes/repeated-polygonal-fixed-source/lane.md`
- `docs/sol/exact-navmesh-routing.md`
  - `docs/lanes/exact-navmesh-routing/lane.md`
  - `docs/lanes/exact-navmesh-routing/lane.toml`
  - `docs/lanes/exact-navmesh-routing/candidates/C000-navmesh-oracle-pack.md`
  - `docs/lanes/exact-navmesh-routing/candidates/C001-portal-corner-graph.md`
- `docs/sol/interpolated-dynamic-replanning.md`
  - `docs/lanes/interpolated-dynamic-replanning/lane.md`
  - `docs/lanes/interpolated-dynamic-replanning/lane.toml`
  - `docs/lanes/interpolated-dynamic-replanning/candidates/C001-incremental-stencil-repair.md`
- `docs/sol/cross-surface-hybrids.md`
  - concepts redistributed into lane candidate notes and `portfolio-policy.md`

## Filtering policy applied

- kept: active contracts, candidate obligations, failure history, decision logic
- dropped: stale snapshots, superseded comparisons, duplicated narrative
