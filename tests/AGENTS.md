# Root product-surface tests

This directory tests the published `condor` consumer facade. It is not an
algorithm, fixture, benchmark, oracle, or capture-test home.

- Keep all root integration coverage under the explicit `product_surface`
  target in `tests/product_surface.rs` and its private modules in
  `tests/product_surface/`.
- Test only consumer-facing contracts: crate-root and documented compatibility
  imports, owner-type identity, feature-gated public paths, quickstarts, and
  the public `SolverPortfolio` surface.
- Consumers depend on Cargo package `condor-pathfinding` and import Rust crate
  `condor`; root tests should exercise that same `condor::{...}` API rather
  than importing implementation crates as their primary route.
- Put algorithm behavior with its owner: runtime/source tests in the owning
  crate, shared fixture conformance in `dev/condor-harness`, and capture or
  report evidence in `dev/condor-bench`.
- Do not add fixture files, `#[path]` links to owner-domain tests, artifact
  assertions, candidate-specific routes, or another root integration target.

The Cargo target is explicitly declared in the root manifest because
`autotests = false`; use the existing `product_surface` route for any valid
root-facade coverage.
