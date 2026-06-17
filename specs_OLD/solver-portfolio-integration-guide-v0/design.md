# Design -- solver-portfolio-integration-guide-v0

## Summary

Add one canonical integration guide packet for `SolverPortfolio`.

## Why this packet now

- `solver-portfolio-api-v0` now answers "what should I use?" for the current
  landed surfaces.
- The README already states that Condor's public API is split by problem model
  rather than a single universal trait.
- That makes the narrowest next user-facing gap an integration guide that shows
  how to apply `SolverPortfolio` recommendations to those split APIs without
  widening the abstraction surface.

## Planned shape

- Add one canonical guide document and/or README section that maps each
  `SolverUseCase` to:
  - the current recommendation status
  - the selected public solver surface
  - the model-specific trait or builder to use
- Add one bounded example surface if needed to demonstrate the intended manual
  integration pattern without attempting runtime generic dispatch.
- Keep the guide aligned with the current best-current picks and `Watch`
  guidance for `FieldDStar`.

## Semantics

- Treat `SolverPortfolio` as recommendation-only.
- Show users how to wire the chosen surface into the existing model-specific
  API shape.
- Preserve the existing split between current ready picks and `Watch` picks.

## Explicit defers

- runtime auto-dispatch from `SolverPortfolioRecommendation` to execution
- any new cross-model trait or generic executor
- algorithm implementation changes
- broader productization families beyond this one guide packet
- family-level practical-navmesh and replanning roadmap work
