# Design -- community-benchmark-atlas-v0

## Summary

Extend Condor's benchmark atlas from repo-native packs into a provenance-aware
community atlas that stages Condor-owned derived families, normalized scenario
rows, and source notes informed by shared benchmark families such as Moving AI
and Iron Harvest.

## Why this packet now

- The current repo already has benchmark/report and atlas substrate, but the
  immediate goal is broader internal stress coverage more than another narrow
  solver descendant.
- Community benchmark suites still provide the best source material for
  topology and instance-design ideas, especially the RTS/grid and
  cross-representation lessons from Moving AI and Iron Harvest.
- Condor's identity already spans grid, navmesh, and exact polygonal work, so
  a provenance-aware derived atlas is a reusable substrate for both algorithm
  improvement and later product surfaces.

## Reuse-first plan

- Reuse the landed atlas foundation and current benchmark scorecard routing.
- Reuse existing fixture and artifact conventions instead of adding a parallel
  benchmark layout.
- Reuse current provenance-first JSON export patterns used by other public
  readiness packets.
- Distill benchmark properties into Condor-owned local families instead of
  vendoring third-party corpus slices into the first packet.
- Store the distilled benchmark research in
  `docs/community-benchmark-derived-research-v0.md` so implementation later
  does not depend on broad external rereads.
- Emit one normalized family-plus-scenario substrate that Condor Lab can browse
  directly without family-specific parsers in the first TUI packet.

## Implementation shape

1. Add one community atlas catalog surface that lists local derived families,
   inspiration source, provenance note, supported problem models, and local
   fixture status.
2. Add one normalized scenario index for all local starter scenarios with
   stable ids, family ids, local paths, preview-friendly stats, and local
   availability flags.
3. Add starter staging for:
   - one Moving AI-derived family that captures transferable grid-map or
     bucketed-scenario properties
   - one Iron Harvest-inspired family that captures transferable RTS obstacle,
     rasterization, or cross-surface stress without copying upstream assets
4. Add docs that explain:
   - which community sources influenced each local family
   - what is Condor-owned versus what remains upstream
   - how citations and provenance notes are preserved
   - how Condor Lab and later scorecard tooling consume the atlas substrate
5. Add one export example and one canonical artifact for the derived atlas and
   normalized scenario rows.
6. Add tests proving the expected family rows, scenario rows, and provenance
   fields remain stable.

## Verification plan

- `cargo test --test community_benchmark_atlas_v0`
- `cargo run --example capture_community_benchmark_atlas`
- `cargo fmt --all`
- `cargo clippy --all-targets --all-features -- -D warnings`
