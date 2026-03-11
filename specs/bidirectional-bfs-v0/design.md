# Design -- bidirectional-bfs-v0

## Summary

Add `BidirectionalBfs` as the next alternate shortest-path baseline for the
current unweighted 4-way grid model, then plug it into the existing
correctness and benchmark/report flow.

This stays within the current surfaces:

- `src/`
- `tests/`
- `benches/`
- `examples/`

It does not change the frozen scenario pack, weighted-terrain semantics, or
the existing `SearchResult` contract.

## Discovery Findings

- `C011` shows that the rooms regression is dominated by severe Manhattan
  heuristic slack, while the warehouse control stays exact-heuristic across all
  popped nodes. That makes another A* micro-tuning packet lower leverage than
  trying a different shortest-path family.
- The current grid semantics are still uniform-cost, 4-way, single-source /
  single-goal. Bidirectional BFS fits that model cleanly and does not require
  heuristic contracts or weighted costs.
- The current correctness fixture pack is already reusable across algorithms.
- The benchmark/report lane is already generic enough that this packet is
  bounded to one new algorithm plus enum/list expansion in the bench and report
  capture flow.

## Proposed Shape

- Add `src/algorithms/bidirectional_bfs.rs`.
- Run one BFS wave from the start and one from the goal, alternating by queue
  depth or frontier availability until:
  - one side exhausts without a meeting node, or
  - a node is discovered from both sides
- Maintain parent links for both directions:
  - forward parents for `start -> meeting`
  - backward parents for `goal -> meeting`
- Reconstruct the final path by:
  - walking forward parents from meeting back to start
  - walking backward parents from meeting back to goal
  - concatenating without duplicating the meeting node
- Count `visited_nodes` as the number of unique settled nodes across both
  waves so the stat stays deterministic and comparable.
- Export `BidirectionalBfs` from `src/algorithms/mod.rs` and `src/lib.rs`.
- Extend `tests/correctness_fixture_pack_v0.rs` so the shared cases run against
  `Bfs`, `AStar`, and `BidirectionalBfs`.
- Extend `benches/baseline.rs` and
  `examples/capture_benchmark_report.rs` to accept `bidirectional-bfs`.

## Verification Plan

- `cargo test`
- `cargo check --benches`
- `cargo bench --bench baseline`
- `cargo run --example capture_benchmark_report -- bidirectional-bfs artifacts/benchmark-reports/bidirectional-bfs-scenario-pack-v0-alpha.json`
- `cargo fmt --all`
- `cargo clippy --all-targets --all-features -- -D warnings`
