# Design -- community-benchmark-atlas-v0

## Summary

Extend Condor's benchmark atlas from repo-native packs into a provenance-aware
community atlas that can stage small local subsets and import metadata for
shared benchmark families such as Moving AI and Iron Harvest.

## Why this packet now

- The current repo already has benchmark/report and atlas substrate, but the
  public roadmap now needs broader benchmark legitimacy more than another small
  solver descendant.
- Community benchmark suites remain the strongest shared comparison surface in
  pathfinding research.
- Condor's identity already spans grid, navmesh, and exact polygonal work, so
  Iron Harvest-style cross-representation benchmarking is especially aligned.

## Reuse-first plan

- Reuse the landed atlas foundation and current benchmark scorecard routing.
- Reuse existing fixture and artifact conventions instead of adding a parallel
  benchmark layout.
- Reuse current provenance-first JSON export patterns used by other public
  readiness packets.

## Implementation shape

1. Add one community atlas catalog surface that lists staged external families,
   provenance, supported problem models, and local staging status.
2. Add manifest-backed starter staging for:
   - one Moving AI family
   - one cross-representation family such as Iron Harvest
3. Add docs that explain:
   - what is staged locally
   - what remains upstream
   - how citations and licenses are preserved
4. Add one export example and one canonical artifact for the staged atlas.
5. Add tests proving the expected family rows and provenance fields remain
   stable.

## Verification plan

- `cargo test --test community_benchmark_atlas_v0`
- `cargo run --example capture_community_benchmark_atlas`
- `cargo fmt --all`
- `cargo clippy --all-targets --all-features -- -D warnings`
