# Tasks -- solver-portfolio-integration-guide-v0

Meta:
- Spec: solver-portfolio-integration-guide-v0 -- canonical integration guide for `SolverPortfolio`
- Depends on:
  - solver-portfolio-api-v0
- Global scope:
  - specs/solver-portfolio-integration-guide-v0/
  - README.md
  - docs/
  - examples/
  - tests/
  - specs/index.md
  - specs/_handoff.md
  - loops/grand-plan-integration/
  - loops/_handoff.md
  - docs/grand-plan-v1.md

## In Progress

## Blocked

## Todo

- [x] T001: Add one bounded user-facing integration guide for applying `SolverPortfolio` recommendations to Condor's split public APIs (owner: worker:codex) (scope: README.md, docs/, examples/, tests/, specs/, loops/, docs/grand-plan-v1.md) (depends: -)
  - Covers: R001, R002, R003, R004, R005, R006, R007
  - Context: `solver-portfolio-api-v0` now exposes the current best-current picks, but Condor still uses model-specific public traits and builders rather than one universal solver interface. The narrowest honest next packet is a canonical guide that shows how to apply those recommendations without inventing a new abstraction layer or changing solver implementations.
  - Read_allowlist: README.md, specs/solver-portfolio-api-v0/, specs/solver-portfolio-integration-guide-v0/, src/solver_portfolio.rs, specs/index.md, specs/_handoff.md, loops/grand-plan-integration/, loops/_handoff.md, docs/grand-plan-v1.md
  - Reuse_targets: README.md, src/solver_portfolio.rs, examples/solver_portfolio_api.rs
  - Autonomy: high
  - Risk: low
  - Complexity: low
  - Bundle_with: -
  - DoD: one canonical integration guide exists for `SolverPortfolio`, any example/docs surfaces remain aligned with the current recommendation mapping, and the packet preserves the recommendation-only boundary.
  - Validation: cargo test --test solver_portfolio_api_v0; cargo run --example solver_portfolio_api; cargo run --example solver_portfolio_integration_guide; cargo fmt --all; cargo clippy --all-targets --all-features -- -D warnings
  - Escalate if: the packet requires runtime auto-dispatch, a new generic abstraction layer, or solver implementation changes.
  - Verification_mode: required
  - Verification_status: passed
  - Started_at: 2026-03-16T16:47:28Z
  - Completed_at: 2026-03-16T16:47:28Z
  - Completion note: Landed one bounded integration-guide packet for `SolverPortfolio`, adding canonical docs and example guidance for wiring recommendations into Condor's split public APIs while preserving the recommendation-only boundary.
  - Validation result: `cargo test --test solver_portfolio_api_v0`, `cargo run --example solver_portfolio_api`, `cargo run --example solver_portfolio_integration_guide`, `cargo fmt --all`, and `cargo clippy --all-targets --all-features -- -D warnings` passed.
  - Implemented_by: worker:codex
  - Verified_by: worker:codex

## Done

- Packet status: `T001` completed on 2026-03-16; broader productization families remain deferred outside this packet.
