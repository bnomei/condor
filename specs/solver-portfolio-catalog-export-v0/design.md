# Design -- solver-portfolio-catalog-export-v0

## Summary

The repo already has the recommendation facade, the canonical integration
guide, and the reusable Rust-side catalog. The next thin ecosystem-facing gap
is a canonical export command and artifact that present the same portfolio
matrix in machine-readable form for tooling, docs generation, and ecosystem
consumers.

## Reuse-first plan

- Reuse `SolverPortfolio::catalog()` as the only recommendation matrix source.
- Reuse `src/solver_portfolio.rs` for solver, integration-surface, use-case,
  and status naming.
- Reuse the repo's established capture/export pattern from example-driven JSON
  artifact generators.

## Implementation shape

1. Add lightweight naming helpers in `src/solver_portfolio.rs`:
   - `SolverUseCase::slug()`
   - `SolverRecommendationStatus::slug()`
   - `SolverPortfolioRecommendation::solver()`
   - `SolverPortfolioRecommendation::integration_surface()`
2. Add `examples/capture_solver_portfolio_catalog.rs` that:
   - maps `SolverPortfolio::catalog()` into a serializable export row
   - writes pretty JSON to a default artifact path
   - accepts an optional output path override
3. Add one integration-style test that runs the export command, parses the
   resulting JSON, and asserts stable row coverage plus watch/use guidance.
4. Add one small user-facing doc for the export surface.

## Verification plan

- `cargo test --test solver_portfolio_catalog_v0 --test solver_portfolio_catalog_export_v0`
- `cargo run --example capture_solver_portfolio_catalog`
- `cargo fmt --all`
- `cargo clippy --all-targets --all-features -- -D warnings`
