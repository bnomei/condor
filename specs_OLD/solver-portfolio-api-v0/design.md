# Design -- solver-portfolio-api-v0

## Summary

Add one thin recommendation facade that exposes the repo’s current
best-current-pick guidance as a bounded public API.

## Why this packet now

- `grand-plan-integration/C024` is blocked because the remaining algorithm
  branches are family-level.
- The repo already has a strong set of landed solver descendants plus a README
  section that names the current best picks.
- A thin recommendation API productizes that guidance without inventing a new
  universal solver trait or reopening algorithm-family work.

## Planned shape

- Add a new `solver_portfolio` module.
- Expose:
  - `SolverUseCase`
  - `SolverRecommendationStatus`
  - `SolverSurface`
  - `SolverPortfolioRecommendation`
  - `SolverPortfolio::recommend(...)`
- Return small immutable recommendation values containing:
  - the requested use case
  - the recommended public solver surface
  - a `UseNow` or `Watch` status
  - a short rationale tied to the current README guidance

## Semantics

- Map static unweighted grids to `AStar`.
- Map weighted grids to `Dijkstra`.
- Map dynamic grid replanning to `DStarLite`.
- Map any-angle grids to `Anya`.
- Map exact polygonal scenes to `VisibilityGraph`.
- Map repeated polygonal fixed-source queries to
  `ContinuousShortestPathMap`.
- Map exact navmesh routing to `TRAStarBuilder`.
- Map interpolated dynamic replanning to `FieldDStar` with `Watch` status.

## Explicit defers

- any new universal cross-model trait
- auto-dispatching or executing the chosen solver
- new solver tuning knobs or recommendation heuristics
- deeper productization families beyond this one mapping facade
- algorithm-family roadmap narrowing or implementation changes
