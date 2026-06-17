# Design -- rectangular-symmetry-reduction-v0

## Summary

Add `RectangularSymmetryReduction` as the next specialized uniform-cost grid
candidate for the current 4-way pathfinding contract, then plug it into the
existing correctness and benchmark/report flow.

This spec stays within:

- `src/`
- `tests/`
- `benches/`
- `examples/`

It does not change the frozen scenario pack, weighted-terrain semantics,
diagonal movement, or the existing `SearchResult` contract.

## Discovery Findings

- `C011` and `C012` isolated a rooms-heavy case where the current
  Manhattan-guided `AStar` remains the lone runtime loss.
- The primary-source pathfinding references now split the next specialized
  candidates more clearly:
  - Jump Point Search is a real uniform-cost grid family, but its original
    formulation is not a clean low-risk fit for the current 4-way-only
    contract.
  - rectangular symmetry reduction is explicitly targeted at 4-connected grid
    maps with rooms/corridors, which matches the repo's current movement model
    and open loss shape more directly.
- The current codebase already has the reusable plumbing needed for another
  bounded algorithm packet:
  - shared correctness pack
  - shared path-validation helpers
  - manifest-backed benchmark harness
  - canonical report capture and comparison flow

## Proposed Shape

- Add `src/algorithms/rectangular_symmetry_reduction.rs`.
- Implement `RectangularSymmetryReduction` as a search strategy specialized for
  4-way uniform-cost grids that reduces interior room symmetry through
  rectangle-aware macro expansion or an equivalent reduced-state representation.
- Because the current public API has no persistent grid cache, `v0` may perform
  decomposition or reduced-state setup per query as long as correctness and the
  current benchmark/report surfaces remain intact.
- Reconstruct the final path by expanding any macro edge back into exact
  one-cell cardinal steps so the current fixture pack can keep asserting path
  validity and exact-shape cases.
- Export `RectangularSymmetryReduction` from `src/algorithms/mod.rs` and
  `src/lib.rs`.
- Extend `tests/correctness_fixture_pack_v0.rs` so the shared cases run against
  `Bfs`, `AStar`, `BidirectionalBfs`, and `RectangularSymmetryReduction`.
- Extend `benches/baseline.rs` and
  `examples/capture_benchmark_report.rs` to accept
  `rectangular-symmetry-reduction`.

## Verification Plan

- `cargo test`
- `cargo check --benches`
- `cargo bench --bench baseline`
- `cargo run --example capture_benchmark_report -- rectangular-symmetry-reduction artifacts/benchmark-reports/rectangular-symmetry-reduction-scenario-pack-v0-alpha.json`
- `cargo fmt --all`
- `cargo clippy --all-targets --all-features -- -D warnings`

## Escalation Notes

- If a full rectangle-decomposition packet is too broad for one pass, split the
  implementation into a narrower room/corridor macro-edge packet instead of
  forcing an incomplete reduction under this spec.
