# Public API Curation v0

This packet turns the audited public surface catalog into one curated entrypoint map that future quickstarts, scorecards, and release docs can consume without guesswork.

## Primary entrypoints by problem model

### Grid and dynamic-grid pathfinding
- `Grid`, `Point`, `SearchRequest`, and `Pathfinder` remain the canonical primitives for static grid traversal.
- The recommended solver exports are `AStar`, `Dijkstra`, `Bfs`, `BidirectionalBfs`, `JumpPointSearch`, and `RectangularSymmetryReduction` so consumers can pick the tuned exact comparator for uniform, weighted, or symmetry-reduced grids.
- For dynamic grids, `GridReplanner` and `DStarLite` are the curated entrypoints into the replanning contract documented by the same README guidance that drives the solver portfolio.

### Any-angle grid paths
- The curated entrypoints are `AnyAnglePathfinder`, `ThetaStar`, `LazyThetaStar`, and `Anya`, with `Anya` singled out as the current recommended pick for any-angle scenarios.

### Polygonal scenes
- Use `Point2`, `PolygonScene`, `PolygonSearchRequest`, and `PolygonPathfinder` for exact polygonal fixtures.
- `VisibilityGraph` and `ContinuousShortestPathMap` remain the curated solver surfaces for exact polygonal queries and repeated fixed-source reuse, respectively.

### Navmesh routing
- The curated navmesh entrypoints are `Navmesh`, `NavmeshQuery`, `NavmeshPathfinder`, `PreparedNavmeshBuilder`, `TRAStarBuilder`, and the associated prepared navmesh exports so practitioners can build and query practical navmesh fixtures deterministically.

### Recommendation and discovery
- `SolverPortfolio`, `SolverUseCase`, `SolverPortfolioRecommendation`, `SolverSurface`, and `SolverRecommendationStatus` remain the curated exports for the recommendation facade, alongside the `SolverPortfolio::recommend` and `SolverPortfolio::catalog` helpers.
- `condor_bench::consumer_surface_index::ConsumerSurfaceIndex::catalog` indexes the canonical recommendation-to-doc/capture/cost matrix without widening the crate-root algorithm surface.
- `condor_bench::public_surface_audit::PublicSurfaceAudit::catalog` returns the audit baseline that anchors this curation.

### Replanning and capture
- `FieldDStar`, `GridReplanner`, and `InterpolatedGridReplanner` stay as the curated dynamic and interpolated replanning entrypoints, supplemented by `condor_bench::replanning_capture_catalog::InterpolatedReplanningCaptureCatalog::catalog` for the current trace packs.

## Supporting surfaces
- [`README.md`](README.md) links to this curated map, the solver portfolio guide, the consumer-surface index, the interpolated replanning capture catalog, and the audit baseline.
- [`docs/solver-portfolio-integration-guide-v0.md`](docs/solver-portfolio-integration-guide-v0.md) documents how to bridge `SolverPortfolio` recommendations into the curated entrypoints above.
- [`docs/consumer-surface-index-v0.md`](docs/consumer-surface-index-v0.md) describes the discovery catalog that indexes the recommendation, guide, catalog, and export surfaces.
- [`docs/interpolated-replanning-capture-catalog-v0.md`](docs/interpolated-replanning-capture-catalog-v0.md) and `examples/capture_interpolated_replanning_capture_catalog.rs` are the supporting stability surface for interpolated trace packs.
- [`docs/public-surface-audit-v0.md`](docs/public-surface-audit-v0.md) holds the canonical audit ledger that this packet curates.
- [`docs/lanes/README.md`](docs/lanes/README.md) is the canonical lane-by-lane
  spec index for canonical and candidate lifecycle tracking.
- [`docs/promotion/README.md`](docs/promotion/README.md) defines shared
  lifecycle, gate, and migration policy across lanes.

## Non-goals
- This packet does not add a universal cross-model solver trait or runtime dispatch layer; the curated map preserves the split public API and lets callers wire model-specific exports explicitly.
- It does not change any underlying algorithm semantics, so the existing benchmarks, fixtures, and capture tools remain valid for each entrypoint.
- It does not shrink the set of audited surfaces; if the audit catalog already highlights ambiguity, that ambiguity stays documented here rather than being hidden by this curation.

## Validation
- `tests/public_api_curation_v0.rs` exercises the curated entrypoints so the compiler proves they remain reachable under the curated map.
