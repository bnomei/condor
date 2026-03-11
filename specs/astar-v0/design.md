# Design -- astar-v0

## Summary

Add a first `AStar` implementation for the current unweighted 4-way grid
baseline and validate it against the existing correctness fixtures.

This spec stays within the current algorithm surface:

- `src/`
- `tests/`

It does not introduce weighted terrain, diagonal movement, or new benchmark
artifact rules.

## Discovery Findings

- The current public search contract is already stable enough for another
  shortest-path algorithm: `Pathfinder`, `SearchRequest`, `SearchResult`, and
  `SearchStats` are sufficient.
- `Bfs` already defines the baseline semantics for start/goal validity,
  unreachable handling, and path reconstruction.
- The current correctness fixture pack in `tests/correctness_fixture_pack_v0.rs`
  is small, deterministic, and a good first shared acceptance gate for A*.
- The benchmark/report lanes are now stable enough that `astar-v0` can land as
  an algorithm-only packet without also broadening benchmark tooling in the
  same change.

## Proposed Shape

- Add `src/algorithms/astar.rs` implementing `Pathfinder` for `AStar`.
- Export `AStar` from `src/algorithms/mod.rs` and `src/lib.rs`.
- Use a binary heap frontier ordered by `g + h`, where:
  - `g` is the discovered cost from start
  - `h` is Manhattan distance to goal
- Reconstruct the final path through parent links just like BFS.
- Preserve the current no-path behavior:
  - invalid start or goal -> `SearchResult::not_found(0)`
  - blocked start or goal -> `SearchResult::not_found(0)`
  - `start == goal` -> single-step path with `visited_nodes = 1`
- Extend the correctness fixture pack so the same starter cases run against
  both `Bfs` and `AStar`.

## Verification Plan

- `cargo test`
- `cargo check --benches`
- `cargo run --example capture_benchmark_report -- artifacts/benchmark-reports/bfs-scenario-pack-v0-alpha.json`
- `cargo fmt --all`
- `cargo clippy --all-targets --all-features -- -D warnings`
