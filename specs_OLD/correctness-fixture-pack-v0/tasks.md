# Tasks -- correctness-fixture-pack-v0

Meta:
- Spec: correctness-fixture-pack-v0 -- starter correctness fixture pack
- Depends on: none
- Global scope:
  - `tests/`

## In Progress

- (none)

## Blocked

- (none)

## Todo
- (none)

## Done

- [x] T001: add the starter integration test module and cover unique-path plus no-path toys (owner: worker:019cdd30-6676-7930-9aa9-bea369a06650) (scope: `tests/`) (depends: -)
  - Covers: R001, R002, R005, R006
  - Context: The current public API already exposes `Bfs`, `Grid`, `Cell`, `Point`, `SearchRequest`, `SearchResult`, and `SearchStats`. `docs/correctness-oracle-v0.md` defines unique-path toys as exact-path plus exact-cost cases and unreachable toys as explicit no-path cases. Weighted executable fixtures stay deferred in this spec.
  - Reuse_targets: `src/algorithms/bfs.rs` test fixture patterns
  - Autonomy: high
  - Risk: low
  - Complexity: medium
  - Bundle_with: T002
  - Verification_mode: mayor
  - Verification_status: passed
  - DoD: `tests/correctness_fixture_pack_v0.rs` exists and covers at least one reachable unique-path case and one unreachable case through the public API.
  - Validation: `cargo test`; `cargo fmt --all`; `cargo clippy --all-targets --all-features -- -D warnings`
  - Escalate if: the current public API cannot express the needed assertions without changing non-test code.

- [x] T002: add multi-shortest-path and chokepoint coverage without over-constraining tie behavior (owner: worker:019cdd30-6676-7930-9aa9-bea369a06650) (scope: `tests/`) (depends: T001)
  - Covers: R003, R004, R006
  - Context: `docs/correctness-oracle-v0.md` requires exact cost but non-canonical path shape for tie-heavy cases, and unique-path-only exact step assertions for fixtures intentionally designed that way.
  - Reuse_targets: `tests/correctness_fixture_pack_v0.rs`
  - Autonomy: high
  - Risk: low
  - Complexity: medium
  - Verification_mode: mayor
  - Verification_status: passed
  - DoD: the integration pack includes at least one multi-shortest-path case and one structural chokepoint case with assertions aligned to the oracle-level policy.
  - Validation: `cargo test`; `cargo fmt --all`; `cargo clippy --all-targets --all-features -- -D warnings`
  - Escalate if: fixture design reveals missing public result semantics that belong in a separate spec.
