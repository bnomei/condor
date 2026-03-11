# Tasks -- path-validation-helpers-v0

Meta:
- Spec: path-validation-helpers-v0 -- reusable integration-test oracle helpers
- Depends on: `correctness-fixture-pack-v0`
- Global scope:
  - `tests/`

## In Progress

- (none)

## Blocked

- (none)

## Todo

- (none)

## Done

- [x] T001: add a shared integration-test support module for valid-path, exact-cost, and no-path assertions (owner: mayor) (scope: `tests/`) (depends: -)
  - Covers: R001, R002, R003, R004
  - Context: the starter correctness pack now covers three algorithms, so the repeated oracle logic should be centralized before more algorithms land.
  - Reuse_targets: `tests/correctness_fixture_pack_v0.rs`; `docs/correctness-oracle-v0.md`
  - Autonomy: high
  - Risk: low
  - Complexity: low
  - Bundle_with: T002
  - Verification_mode: mayor
  - Verification_status: passed
  - DoD: `tests/support/mod.rs` exists and provides reusable helpers for found-path extraction, exact-cost, no-path, and valid-path assertions with contextual failure messages.
  - Validation: `cargo test`; `cargo fmt --all`; `cargo clippy --all-targets --all-features -- -D warnings`
  - Escalate if: helper extraction requires widening the public crate API or changing `SearchResult` semantics.

- [x] T002: refactor the starter correctness fixture pack to consume the shared helpers without weakening existing assertions (owner: mayor) (scope: `tests/`) (depends: T001)
  - Covers: R005
  - Context: the fixture pack should become the first consumer of the helper surface so later algorithm specs reuse the same proven assertions.
  - Reuse_targets: `tests/correctness_fixture_pack_v0.rs`; `tests/support/mod.rs`
  - Autonomy: high
  - Risk: low
  - Complexity: low
  - Verification_mode: mayor
  - Verification_status: passed
  - DoD: `tests/correctness_fixture_pack_v0.rs` uses the helper surface for reusable oracle logic while preserving its exact-shape and chokepoint-specific checks.
  - Validation: `cargo test`; `cargo fmt --all`; `cargo clippy --all-targets --all-features -- -D warnings`
  - Escalate if: the current fixtures need broader path or stats semantics that belong in a separate correctness packet.
