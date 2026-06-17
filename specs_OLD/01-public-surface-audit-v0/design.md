# Design -- public-surface-audit-v0

## Summary

Add one canonical audit surface over the public-facing Condor surfaces that are
already scattered across the crate root, README, portfolio guidance, discovery
index, and replanning capture catalog.

## Why this packet now

- The repo already has multiple landed user-facing productization surfaces, but
  no single audit baseline that says exactly what an external adopter can see.
- `public-readiness` needs a reuse-first inventory before it curates entry
  points, publishes quickstarts, or classifies stability.
- The required inputs are already stable and repo-local:
  `src/lib.rs`, `README.md`, `src/solver_portfolio.rs`,
  `src/consumer_surface_index.rs`, and `src/replanning_capture_catalog.rs`.

## Reuse-first plan

- Reuse crate-root export names from `src/lib.rs`.
- Reuse current recommendation and readiness cues from `SolverPortfolio`.
- Reuse current packet and artifact routing from `ConsumerSurfaceIndex`.
- Reuse current capture/report routing from
  `InterpolatedReplanningCaptureCatalog`.
- Reuse current user-facing wording from `README.md` and the landed docs before
  creating any new labels.

## Implementation shape

1. Add `src/public_surface_audit.rs` containing:
   - a category enum
   - a readiness or role enum
   - one immutable row type
   - one static catalog covering the current public-facing surface set
2. Export the audit types from `src/lib.rs`.
3. Add `examples/capture_public_surface_audit.rs` that writes pretty JSON to
   `artifacts/catalogs/public-surface-audit-v0.json` and supports an optional
   output-path override.
4. Add `tests/public_surface_audit_v0.rs` that proves the expected surface set,
   category split, and export parsing remain stable.
5. Add `docs/public-surface-audit-v0.md` and a README pointer that position the
   audit as the baseline for the rest of `public-readiness`.

## Verification plan

- `cargo test --test public_surface_audit_v0`
- `cargo run --example capture_public_surface_audit`
- `cargo fmt --all`
- `cargo clippy --all-targets --all-features -- -D warnings`
