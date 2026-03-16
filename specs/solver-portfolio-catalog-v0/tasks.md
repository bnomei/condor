# Tasks -- solver-portfolio-catalog-v0

Meta:
- Spec: solver-portfolio-catalog-v0 -- stable catalog surface for `SolverPortfolio`
- Depends on:
  - solver-portfolio-api-v0
  - solver-portfolio-integration-guide-v0
- Global scope:
  - specs/solver-portfolio-catalog-v0/
  - src/solver_portfolio.rs
  - src/lib.rs
  - tests/
  - examples/
  - docs/
  - README.md
  - specs/index.md
  - specs/_handoff.md
  - loops/ecosystem-productization-selection/
  - loops/grand-plan-integration/
  - loops/_handoff.md
  - docs/grand-plan-v1.md

## In Progress

## Blocked

## Todo

- [x] T001: Implement one bounded catalog surface for the landed `SolverPortfolio` recommendation matrix and integration guidance (owner: worker:codex) (scope: src/solver_portfolio.rs, src/lib.rs, tests/, examples/, docs/, README.md, specs/, loops/, docs/grand-plan-v1.md) (depends: -)
  - Covers: R001, R002, R003, R004, R005, R006, R007
  - Context: The landed recommendation facade and integration guide now duplicate the same portfolio matrix and next-step guidance in multiple user-facing surfaces. The narrowest honest ecosystem/productization follow-on is a reusable catalog API that lets docs/examples/tooling consume one shared source of truth without inventing a new abstraction layer.
  - Read_allowlist: specs/solver-portfolio-catalog-v0/, specs/solver-portfolio-api-v0/, specs/solver-portfolio-integration-guide-v0/, src/solver_portfolio.rs, README.md, docs/solver-portfolio-integration-guide-v0.md, examples/solver_portfolio_api.rs, examples/solver_portfolio_integration_guide.rs, specs/index.md, specs/_handoff.md, loops/ecosystem-productization-selection/, loops/grand-plan-integration/, loops/_handoff.md, docs/grand-plan-v1.md
  - Reuse_targets: src/solver_portfolio.rs, docs/solver-portfolio-integration-guide-v0.md, examples/solver_portfolio_integration_guide.rs
  - Autonomy: high
  - Risk: low
  - Complexity: low
  - Bundle_with: -
  - DoD: one stable catalog surface exists, docs/examples reuse it instead of duplicating the matrix manually, and tests prove the catalog stays consistent with `SolverPortfolio::recommend(...)`.
  - Validation: cargo test --test solver_portfolio_api_v0 --test solver_portfolio_catalog_v0; cargo run --example solver_portfolio_api; cargo run --example solver_portfolio_integration_guide; cargo run --example solver_portfolio_catalog; cargo fmt --all; cargo clippy --all-targets --all-features -- -D warnings
  - Escalate if: implementation requires runtime auto-dispatch, a new universal abstraction layer, or solver implementation changes.
  - Verification_mode: required
  - Verification_status: passed
  - Started_at: 2026-03-16T16:54:24Z
  - Completed_at: 2026-03-16T16:54:24Z
  - Completion note: Landed one bounded solver-portfolio catalog packet, exposing the current recommendation matrix and manual next-step guidance as a reusable shared source for docs/examples/tooling without widening the abstraction surface.
  - Validation result: `cargo test --test solver_portfolio_api_v0 --test solver_portfolio_catalog_v0`, `cargo run --example solver_portfolio_api`, `cargo run --example solver_portfolio_integration_guide`, `cargo run --example solver_portfolio_catalog`, `cargo fmt --all`, and `cargo clippy --all-targets --all-features -- -D warnings` passed.
  - Implemented_by: worker:codex
  - Verified_by: worker:codex

## Done

- Packet status: `T001` completed on 2026-03-16; broader ecosystem/productization families remain deferred outside this packet.
