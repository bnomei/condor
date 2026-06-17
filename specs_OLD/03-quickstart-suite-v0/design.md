# Design -- quickstart-suite-v0

## Summary

Create one canonical quickstart suite that sits on top of the curated public
entrypoint map and turns Condor's best-current public surfaces into runnable
onboarding flows.

## Why this packet now

- `public-api-curation-v0` establishes the preferred external entrypoints.
- The next public-readiness gap is onboarding: the repo has examples, but not
  yet one canonical suite that external adopters can follow in order.
- This packet stays productization-oriented by reusing existing examples,
  portfolio guidance, and docs rather than adding algorithm work.

## Reuse-first plan

- Reuse `README.md` and the curated entrypoint map from
  `public-api-curation-v0`.
- Reuse existing example patterns for `SolverPortfolio`, grid search,
  polygonal search, repeated-query polygonal preprocessing, and navmesh search.
- Reuse `docs/solver-portfolio-integration-guide-v0.md`,
  `docs/consumer-surface-index-v0.md`, and current docs as supporting links
  instead of duplicating their full content.

## Implementation shape

1. Add `docs/quickstart-suite-v0.md` with ordered onboarding tracks:
   - choose a solver via `SolverPortfolio`
   - run a grid search
   - run an exact polygonal query
   - preprocess and query a repeated polygonal map
   - run an exact navmesh query
2. Add or refine dedicated runnable examples under `examples/` where current
   examples are not yet quickstart-grade.
3. Add a quickstart smoke test file that compiles or exercises the suite
   examples named by the doc.
4. Refresh README routing so new users land on the suite before the deeper
   reference docs.

## Verification plan

- `cargo test --test quickstart_suite_v0`
- `cargo run --example solver_portfolio_api`
- `cargo fmt --all`
- `cargo clippy --all-targets --all-features -- -D warnings`
