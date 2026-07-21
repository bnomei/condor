# public-surface-audit-v0

`condor_bench::public_surface_audit::PublicSurfaceAudit` is the canonical baseline
inventory for Condor's current external-facing surfaces.

It centralizes the surfaces that Condor currently presents across:

- crate-root public entrypoints in `src/lib.rs`
- README public API entrypoints and best-current-pick guidance
- `SolverPortfolio`
- `condor_bench::consumer_surface_index::ConsumerSurfaceIndex`
- `condor_bench::replanning_capture_catalog::InterpolatedReplanningCaptureCatalog`

Use this audit as the baseline input for:

- `public-api-curation-v0`
- `quickstart-suite-v0`
- `benchmark-scorecard-v0`
- `stability-matrix-v0`
- `release-readiness-v0`

## Canonical surfaces

- `condor_bench::public_surface_audit::PublicSurfaceAudit::catalog()`
- `cargo run -p condor-bench --example capture_public_surface_audit`
- `artifacts/catalogs/public-surface-audit-v0.json`

## Notes

- The audit is descriptive, not prescriptive.
- It does not change solver behavior or recommendations.
- Some rows intentionally point back to `src/lib.rs` when the current public
  documentation is still crate-root-first for that surface.
