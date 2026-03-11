# Design -- path-validation-helpers-v0

## Summary

Extract a small shared assertion surface for integration tests under `tests/`
so the repo can reuse current `v0` correctness semantics across a growing
algorithm matrix.

This spec stays inside:

- `tests/`

It does not widen the public crate API, change the current correctness policy,
or introduce weighted semantics.

## Discovery Findings

- `tests/correctness_fixture_pack_v0.rs` currently embeds reusable oracle logic
  directly in one integration test file.
- The existing assertions already encode the right `v0` behavior: exact-cost,
  no-path, and cardinal valid-path checks.
- The helper surface should stay test-local rather than moving into `src/`,
  because these assertions support repository correctness policy rather than the
  library's runtime API.
- Exact-shape and fixture-specific structural assertions still belong in the
  individual tests; the helper layer should only centralize reusable oracle
  logic.

## Proposed Shape

- Add `tests/support/mod.rs` as the shared integration-test helper module.
- Provide helpers for:
  - extracting a found path with contextual failure output
  - asserting exact path cost
  - asserting no-path results
  - asserting path validity under the current 4-way grid semantics
- Refactor `tests/correctness_fixture_pack_v0.rs` to use those helpers while
  keeping exact-shape and bridge-specific assertions local to the fixtures.

## Verification Plan

- `cargo test`
- `cargo fmt --all`
- `cargo clippy --all-targets --all-features -- -D warnings`
