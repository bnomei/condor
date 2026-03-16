# Tasks -- solver-portfolio-api-v0

Meta:
- Spec: solver-portfolio-api-v0 -- thin user-facing recommendation facade for current solver picks
- Depends on:
  - dynamic-replanning-foundation-v0
  - d-star-lite-v0
  - any-angle-grid-foundation-v0
  - anya-v0
  - continuous-shortest-path-map-v0
  - visibility-graph-v0
  - prepared-navmesh-foundation-v0
  - tra-star-v0
  - field-d-star-v0
  - tra-star-waypoint-database-policy-profile-v1
- Global scope:
  - specs/solver-portfolio-api-v0/
  - src/solver_portfolio.rs
  - src/lib.rs
  - tests/
  - examples/
  - README.md
  - specs/index.md
  - specs/_handoff.md
  - loops/grand-plan-integration/
  - loops/_handoff.md
  - docs/grand-plan-v1.md

## In Progress

## Blocked

## Todo

- [x] T001: Implement one bounded solver-portfolio recommendation API over the repo’s current best-current picks (owner: worker:codex) (scope: src/solver_portfolio.rs, src/lib.rs, tests/, examples/, README.md, specs/, loops/, docs/grand-plan-v1.md) (depends: -)
  - Covers: R001, R002, R003, R004, R005, R006, R007
  - Context: Add exactly one user-facing recommendation facade that maps supported use cases to the current recommended landed solver surfaces already documented in the repo. Reuse existing public solver types and current README guidance. Preserve the “watch `FieldDStar`” stance for interpolated replanning. Do not introduce a new universal trait, runtime auto-dispatch, or any algorithm implementation changes.
  - Read_allowlist: README.md, specs/solver-portfolio-api-v0/, src/lib.rs, src/solver_portfolio.rs, specs/index.md, specs/_handoff.md, loops/grand-plan-integration/, loops/_handoff.md, docs/grand-plan-v1.md
  - Reuse_targets: README.md, src/lib.rs
  - Autonomy: high
  - Risk: low
  - Complexity: low
  - Bundle_with: -
  - DoD: one public recommendation facade exists, README and example usage document it, tests verify the stable mapping and status semantics, and control-plane surfaces are synchronized to the landed packet.
  - Validation: cargo test --test solver_portfolio_api_v0; cargo run --example solver_portfolio_api; cargo fmt --all; cargo clippy --all-targets --all-features -- -D warnings
  - Escalate if: implementation requires a new generic abstraction layer, runtime execution orchestration, or changes to underlying solver implementations.
  - Verification_mode: required
  - Verification_status: passed
  - Started_at: 2026-03-16T16:27:15Z
  - Completed_at: 2026-03-16T16:27:15Z
  - Completion note: Landed one bounded solver-portfolio API that productizes the repo’s current best-current picks as a public recommendation facade without changing solver implementations.
  - Validation result: `cargo test --test solver_portfolio_api_v0`, `cargo run --example solver_portfolio_api`, `cargo fmt --all`, `cargo clippy --all-targets --all-features -- -D warnings` passed.
  - Implemented_by: worker:codex
  - Verified_by: worker:codex

## Done

- Packet status: `T001` completed on 2026-03-16; broader productization families remain deferred outside this packet.
