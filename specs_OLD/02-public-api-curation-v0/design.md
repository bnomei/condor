# Design -- public-api-curation-v0

## Summary

Turn the raw public-surface audit into one curated external entrypoint map that
future quickstarts, scorecards, and release docs can reuse directly.

## Why this packet now

- `public-surface-audit-v0` inventories what the repo currently exposes.
- The next external-adoption gap is curation, not more discovery: users still
  need one deliberate answer for which crate-root imports and supporting docs
  count as the preferred entrypoint set.
- `src/lib.rs` and `README.md` already contain the core raw material; this
  packet curates that material without changing algorithm behavior.

## Reuse-first plan

- Reuse the audited surface set from `public-surface-audit-v0`.
- Reuse current model guidance in `README.md`.
- Reuse the current productization surfaces in `SolverPortfolio`,
  `ConsumerSurfaceIndex`, and `InterpolatedReplanningCaptureCatalog`.
- Prefer regrouping, clarifying, and documenting existing exports over adding
  new types.

## Implementation shape

1. Refine `src/lib.rs` export organization or comments only where needed to
   make the curated public map explicit.
2. Add `docs/public-api-curation-v0.md` that names:
   - primary crate-root imports by problem model
   - supporting recommendation and discovery surfaces
   - explicit non-goals such as universal dispatch
3. Refresh the README public-entrypoint sections to match the curated map.
4. Add `tests/public_api_curation_v0.rs` with compile-style coverage for the
   curated import set and any public names the README now recommends.

## Verification plan

- `cargo test --test public_api_curation_v0`
- `cargo fmt --all`
- `cargo clippy --all-targets --all-features -- -D warnings`
