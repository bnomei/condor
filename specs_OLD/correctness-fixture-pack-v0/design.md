# Design -- correctness-fixture-pack-v0

## Summary

Implement the first correctness fixture pack as integration tests under
`tests/`, using the public API exported by `condor` today.

This spec intentionally does not introduce a fixture manifest format yet.
The goal is to land bounded correctness coverage quickly, based on
`docs/correctness-oracle-v0.md`, without blocking on the broader fixture and
benchmark schema work.

## Discovery Findings

- The current public API already exposes `Bfs`, `Grid`, `Cell`, `Point`,
  `SearchRequest`, `SearchResult`, and `SearchStats`.
- Existing BFS tests live inside `src/algorithms/bfs.rs` and already cover one
  reachable unique-path case and one unreachable case.
- There is no `tests/` directory yet, so the first fixture pack can define the
  initial integration-test structure cleanly.
- `docs/correctness-oracle-v0.md` defines three oracle levels and the initial
  fixture classes; weighted executable fixtures are explicitly deferred.

## Proposed Shape

- Add `tests/correctness_fixture_pack_v0.rs`.
- Keep the fixtures code-local for now as tiny helper builders; do not invent a
  manifest format in this spec.
- Use public API assertions only.
- Preserve the existing BFS unit tests for now; the new integration tests add a
  project-level correctness baseline without forcing immediate test migration.

## Fixture Coverage

The first pack should cover:

- reachable unique-path toy
- unreachable toy
- multi-shortest-path toy
- structural chokepoint toy

Deferred:

- weighted detour toy execution
- external fixtures
- manifest-backed fixture loading

## Verification Plan

- `cargo test`
- `cargo fmt --all`
- `cargo clippy --all-targets --all-features -- -D warnings`
