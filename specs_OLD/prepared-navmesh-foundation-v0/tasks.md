# Tasks — prepared-navmesh-foundation-v0

Meta:
- Spec: prepared-navmesh-foundation-v0 — Prepared navmesh foundation
- Depends on:
  - channel-search-v0
  - ta-star-v0
- Global scope:
  - specs/prepared-navmesh-foundation-v0/
  - src/navmesh/mod.rs
  - src/navmesh/prepared.rs
  - src/navmesh/corridor.rs
  - src/lib.rs
  - tests/prepared_navmesh_foundation_v0.rs
  - specs/_handoff.md
  - loops/_handoff.md

## In Progress

## Blocked

## Todo

## Done

- [x] T001: Implement the reusable prepared-navmesh builder/control surface and deterministic substrate coverage (owner: worker:019cf216-772e-7e22-85f3-75c963cd78c2) (scope: src/navmesh/mod.rs, src/navmesh/prepared.rs, src/navmesh/corridor.rs, src/lib.rs, tests/prepared_navmesh_foundation_v0.rs) (depends: -)
  - Covers: R001, R002, R003, R004, R005, R006, R007
  - Context: Land the reusable builder/prepared substrate required before any preprocessing-aware pragmatic-navmesh descendant can be honest. Reuse the current raw navmesh query and corridor helpers. Do not add direct `TRA*`, descendant-specific preprocessing-heavy policy, or any rebundled family rollout.
  - Read_allowlist: specs/prepared-navmesh-foundation-v0/, specs/channel-search-v0/, specs/ta-star-v0/, src/navmesh/, src/hierarchical.rs, tests/channel_search_v0.rs, tests/ta_star_v0.rs, fixtures/navmesh_pack_v0.toml, docs/grand-plan-v1.md, docs/continuous-competitor-portfolio-v0.md
  - Reuse_targets: src/navmesh/mod.rs, src/navmesh/corridor.rs, src/navmesh/adapter.rs, src/hierarchical.rs
  - Autonomy: high
  - Risk: medium
  - Complexity: medium
  - Bundle_with: -
  - DoD: a public prepared-navmesh builder and prepared artifact exist, preserve current deterministic query semantics, reuse the existing corridor substrate, and land targeted deterministic coverage without introducing a direct descendant algorithm.
  - Validation: cargo test --test prepared_navmesh_foundation_v0; cargo fmt --all; cargo clippy --all-targets --all-features -- -D warnings
  - Escalate if: the control surface cannot be expressed without choosing direct `TRA*` policy; materially algorithm-private preprocessing is required to make the builder useful; required reuse forces benchmark/report-family rewiring outside scope; or preserving current query semantics would require reopening the broader practical-navmesh family packet.
  - Verification_mode: mayor
  - Verification_status: passed
  - Started_at: 2026-03-15T15:21:30+00:00
  - Completed_at: 2026-03-15T15:28:09+00:00
  - Completion note: Landed a reusable prepared-navmesh builder/artifact substrate with explicit build errors and deterministic parity coverage against the current raw navmesh contract, while keeping all descendant-specific policy deferred.
  - Validation result: `cargo test --test prepared_navmesh_foundation_v0` passed with 3 tests; `cargo fmt --all` and `cargo clippy --all-targets --all-features -- -D warnings` passed after an interleaved `cargo clean`.
  - Implemented_by: worker:019cf216-772e-7e22-85f3-75c963cd78c2
  - Verified_by: mayor

- [x] T002: Validate, clean, and close the packet (owner: mayor) (scope: specs/prepared-navmesh-foundation-v0/tasks.md, specs/_handoff.md, loops/_handoff.md) (depends: T001)
  - Covers: -
  - Context: Close the packet only after the worker result proves that the repo now has a reusable prepared-navmesh substrate while all direct descendant policy remains explicitly deferred.
  - Verification_mode: mayor
  - Verification_status: passed
  - DoD: validation evidence is recorded, the task ledger is closed consistently, and the follow-on recommendation stays a descendant packet on top of this substrate instead of reopening the family bundle.
  - Validation: cargo test --test prepared_navmesh_foundation_v0; cargo fmt --all; cargo clippy --all-targets --all-features -- -D warnings
  - Escalate if: the worker reports blocked-spec, unrelated repository breakage prevents a clean `fmt` or `clippy`, or the landing would require pulling `TRA*`, preprocessing-heavy policy, or family rebundling into this packet.
  - Started_at: 2026-03-15T15:28:09+00:00
  - Completed_at: 2026-03-15T15:28:09+00:00
  - Completion note: Closed the substrate packet after targeted deterministic coverage and repo-required Rust hygiene completed cleanly.
  - Validation result: `cargo clean`, `cargo test --test prepared_navmesh_foundation_v0`, `cargo fmt --all`, and `cargo clippy --all-targets --all-features -- -D warnings` completed successfully.
  - Implemented_by: mayor
  - Verified_by: mayor
