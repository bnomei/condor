# Design -- consumer-surface-index-v0

## Summary

The repo now has several landed user-facing productization packets:

- `solver-portfolio-api-v0`
- `solver-portfolio-integration-guide-v0`
- `solver-portfolio-catalog-v0`
- `solver-portfolio-catalog-export-v0`
- `interpolated-replanning-capture-catalog-v0`

These are individually documented, but there is no single stable discovery
surface over them. This packet adds one thin index over that packet set plus a
canonical JSON export.

## Reuse-first plan

- Reuse the current packet ids from the control plane.
- Reuse current docs and artifact paths already tracked in the repo.
- Reuse `SolverPortfolio::catalog()` and
  `InterpolatedReplanningCaptureCatalog::catalog()` only as supporting context,
  not by recomputing their internal rows here.

## Implementation shape

1. Add `src/consumer_surface_index.rs` containing:
   - a domain enum
   - a surface-kind enum
   - one static index row struct
   - one static array over the current five landed consumer packets
2. Export the new index types from `src/lib.rs`.
3. Add `examples/capture_consumer_surface_index.rs` that serializes the index
   to a canonical JSON artifact and supports an optional output-path override.
4. Add one test file that:
   - proves the index covers the current five landed packets
   - runs the export example and parses the JSON
5. Add one short user-facing doc and a README pointer.

## Verification plan

- `cargo test --test consumer_surface_index_v0`
- `cargo run --example capture_consumer_surface_index`
- `cargo fmt --all`
- `cargo clippy --all-targets --all-features -- -D warnings`
