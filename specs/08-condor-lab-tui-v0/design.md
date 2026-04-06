# Design -- condor-lab-tui-v0

## Summary

Add one read-only Ratatui-based terminal workspace that unifies the current
public Condor surfaces: solver picks, discovery catalogs, the derived
community benchmark atlas family/scenario substrate, capture catalogs, and
benchmark-facing artifacts.

## Why this packet now

- Condor already has a strong set of public docs and machine-readable exports,
  but users still have to hop between README, docs, JSON artifacts, and
  examples.
- `community-benchmark-atlas-v0` can now provide a normalized previewable atlas
  substrate built from Condor-owned derived families, so the first TUI can
  browse real local family and scenario rows instead of assuming vendored
  upstream corpus slices.
- Modern Rust TUI tooling is now strong enough that a terminal-native lab is a
  practical product surface rather than a novelty.
- A read-only workspace is the smallest honest first cut and keeps the packet
  bounded.

## Reuse-first plan

- Reuse `SolverPortfolio`, `ConsumerSurfaceIndex`, and the benchmark and
  replanning catalog exports.
- Reuse the normalized derived family and scenario exports from
  `community-benchmark-atlas-v0` as the benchmark browser substrate.
- Reuse current public docs and example commands rather than inventing new
  recommendation logic.
- Reuse crate-local JSON artifacts instead of building a new database or hosted
  backend.

## Implementation shape

1. Add one terminal app or binary for Condor Lab with:
   - left navigation for surface groups
   - detail pane for metadata, docs, and commands
   - artifact or row pane for current capture/benchmark exports
   - family and scenario browser panes for the community benchmark atlas
2. Add one stable internal adapter layer that loads existing public-readiness
   catalogs and derived community atlas exports into TUI view models.
3. Add docs and screenshots or text walkthrough for the launch flow, including
   how local starter scenarios and derived-family provenance notes appear in
   the UI.
4. Add tests for key view-model shaping and startup behavior.

## Verification plan

- `cargo test --test condor_lab_tui_v0`
- `cargo run --bin condor-lab -- --help`
- `cargo fmt --all`
- `cargo clippy --all-targets --all-features -- -D warnings`
