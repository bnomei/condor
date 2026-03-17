# Design -- release-readiness-v0

## Summary

Add one final public-readiness summary that ties together the audit, curation,
quickstarts, benchmark transparency, and stability classification into a
concrete pre-release checklist.

## Why this packet now

- The earlier public-readiness packets produce the required evidence surfaces.
- A final release-readiness summary is the thin integrative step that lets the
  repo present those surfaces as one pre-release gate.
- This stays bounded by documenting and exporting the current state; it does
  not automate release publishing.

## Reuse-first plan

- Reuse the upstream public-readiness docs and exported artifacts directly.
- Reuse the curated entrypoint map and stability matrix instead of inventing a
  new policy source.
- Reuse README command guidance and existing validation commands as checklist
  inputs.

## Implementation shape

1. Add `src/release_readiness.rs` containing:
   - one gate row type
   - one gate-status enum
   - one static snapshot over the upstream public-readiness packets
2. Export the snapshot from `src/lib.rs`.
3. Add `examples/capture_release_readiness.rs` that writes pretty JSON to
   `artifacts/catalogs/release-readiness-v0.json`.
4. Add `tests/release_readiness_v0.rs` that proves the upstream packet set,
   gate routing, and export parsing remain stable.
5. Add `docs/release-readiness-v0.md` and refresh README release guidance to
   point at the summary.

## Verification plan

- `cargo test --test release_readiness_v0`
- `cargo run --example capture_release_readiness`
- `cargo fmt --all`
- `cargo clippy --all-targets --all-features -- -D warnings`
