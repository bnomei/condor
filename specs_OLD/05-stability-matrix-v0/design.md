# Design -- stability-matrix-v0

## Summary

Build one readiness matrix that turns the curated public surfaces, benchmark
scorecard, and existing recommendation signals into an explicit external-facing
stability statement.

## Why this packet now

- `benchmark-scorecard-v0` establishes coverage evidence.
- External users still need one place that says which surfaces are stable
  defaults, which are watch-only, and which are supporting references.
- The repo already carries these signals implicitly in `README.md`,
  `SolverPortfolio`, and the public productization docs.

## Reuse-first plan

- Reuse the curated surface list from `public-api-curation-v0`.
- Reuse `SolverPortfolioRecommendation::status()` semantics for use-now versus
  watch-only lanes.
- Reuse `benchmark-scorecard-v0` for coverage evidence.
- Reuse `ConsumerSurfaceIndex` and the current docs as supporting-surface
  references.

## Implementation shape

1. Add `src/stability_matrix.rs` containing:
   - a stability-class enum
   - one matrix row type
   - one static matrix covering curated public surfaces and supporting packets
2. Export the matrix from `src/lib.rs`.
3. Add `examples/capture_stability_matrix.rs` that writes pretty JSON to
   `artifacts/catalogs/stability-matrix-v0.json`.
4. Add `tests/stability_matrix_v0.rs` that proves the expected classifications,
   evidence routing, and export parsing remain stable.
5. Add `docs/stability-matrix-v0.md` and a README pointer.

## Verification plan

- `cargo test --test stability_matrix_v0`
- `cargo run --example capture_stability_matrix`
- `cargo fmt --all`
- `cargo clippy --all-targets --all-features -- -D warnings`
