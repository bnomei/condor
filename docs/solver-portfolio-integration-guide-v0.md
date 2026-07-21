# Solver Portfolio Integration Guide v0

`SolverPortfolio` is a recommendation surface, not a universal executor.
Use it to decide which current Condor solver surface fits your problem shape,
then wire that recommendation into the model-specific API that Condor already
exposes.

## Canonical source of truth

Use `SolverPortfolio::catalog()` as the canonical user-facing matrix for the
current recommendations and immediate manual next steps.

The runnable example
`examples/solver_portfolio_integration_guide.rs` prints that catalog directly,
and `examples/solver_portfolio_catalog.rs` exposes the same rows in a simple
catalog-oriented output shape for downstream tooling experiments.

## Manual integration pattern

1. Call `SolverPortfolio::recommend(use_case)` when you need one direct pick.
2. Call `SolverPortfolio::catalog()` when you need the full current matrix.
3. Inspect `status()` first.
4. If the status is `UseNow`, wire the returned `solver_surface()` into the
   model-specific trait or builder named by `integration_surface()`.
5. Use `next_step()` as the immediate recommendation for how to apply that row.
6. If the status is `Watch`, keep the recommendation as guidance only and avoid
   presenting it as the fully-settled default for new integrations.

## Boundary of this packet

This guide intentionally does not:

- auto-dispatch a recommendation into runtime execution
- add a universal cross-model solver trait
- change any solver implementation
- hide the split public API shape that Condor already exposes

Lane-level candidate and promotion details live in
[`docs/lanes/README.md`](docs/lanes/README.md), with shared lifecycle/gate
policy in [`docs/promotion/README.md`](docs/promotion/README.md).
