# Design -- solver-portfolio-catalog-v0

## Summary

Add one stable catalog surface for `SolverPortfolio` recommendations and their
immediate manual integration steps.

## Why this packet now

- `solver-portfolio-api-v0` already encodes the current recommendation matrix.
- `solver-portfolio-integration-guide-v0` and the examples now repeat that same
  matrix and next-step guidance in separate places.
- A catalog surface is the smallest honest consolidation packet that keeps the
  productization branch user-facing and thin.

## Planned shape

- Extend `SolverPortfolioRecommendation` with one explicit manual next-step
  field.
- Expose one `SolverPortfolio::catalog()` surface returning the current stable
  recommendation rows.
- Update the existing guide/example surfaces to consume the catalog instead of
  duplicating the matrix manually.
- Add one catalog-focused example and test module.

## Semantics

- Preserve `SolverPortfolio::recommend(...)` as the point lookup API.
- Treat the catalog as recommendation-only metadata.
- Preserve the current split public API shape and `Watch` semantics.

## Explicit defers

- runtime auto-dispatch from catalog rows into execution
- any new universal cross-model solver trait
- algorithm implementation changes
- broader ecosystem/productization families beyond this catalog packet
