# Design -- jump-point-search-v0

## Summary

Add `JumpPointSearch` as the next specialized uniform-cost grid algorithm for
the current 4-way pathfinding contract, then plug it into the existing
correctness and benchmark/report flow.

This spec stays within the current surfaces:

- `src/`
- `tests/`
- `benches/`
- `examples/`

It does not change the frozen scenario pack, weighted-terrain semantics,
diagonal movement, or the existing `SearchResult` contract.

## Discovery Findings

- The current program document explicitly names `Jump Point Search` as a
  candidate family for uniform-cost grids.
- `C011` and `C012` narrowed the open algorithm question:
  - heuristic misalignment is real on the rooms slice
  - plain bidirectional search adds comparison value but does not become the
    new default
- The current codebase already has the reusable plumbing needed for another
  bounded algorithm packet:
  - shared correctness pack
  - manifest-backed benchmark harness
  - canonical report capture and comparison flow
- `bidirectional-a-star` does not have any repo-local design trail today and
  would mostly recombine signals that already exist in `AStar` and
  `BidirectionalBfs`.

## Proposed Shape

- Add `src/algorithms/jump_point_search.rs`.
- Implement `JumpPointSearch` as a uniform-cost grid specialization that:
  - searches over jump-point successors instead of plain cell-by-cell expansion
  - keeps the current shortest-path contract
  - reconstructs a full cardinal path, not only jump points
- Reuse the current frontier, parent-chain, and benchmark/report integration
  patterns from `AStar` and `BidirectionalBfs` where possible.
- Export `JumpPointSearch` from `src/algorithms/mod.rs` and `src/lib.rs`.
- Extend `tests/correctness_fixture_pack_v0.rs` so the shared cases run against
  `Bfs`, `AStar`, `BidirectionalBfs`, and `JumpPointSearch`.
- Extend `benches/baseline.rs` and
  `examples/capture_benchmark_report.rs` to accept `jump-point-search`.

## Verification Plan

- `cargo test`
- `cargo check --benches`
- `cargo bench --bench baseline`
- `cargo run --example capture_benchmark_report -- jump-point-search artifacts/benchmark-reports/jump-point-search-scenario-pack-v0-alpha.json`
- `cargo fmt --all`
- `cargo clippy --all-targets --all-features -- -D warnings`

## Escalation Notes

- If the current 4-way contract makes full Jump Point Search too brittle or
  too broad for one packet, split the work into a narrower corridor-skipping
  packet instead of forcing a half-correct implementation under this spec.
