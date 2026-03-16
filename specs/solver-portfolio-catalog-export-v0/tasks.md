# Tasks -- solver-portfolio-catalog-export-v0

Meta:
- Spec: solver-portfolio-catalog-export-v0 -- canonical machine-readable export for the landed solver portfolio catalog
- Depends on:
  - solver-portfolio-api-v0
  - solver-portfolio-integration-guide-v0
  - solver-portfolio-catalog-v0
- Global scope:
  - specs/solver-portfolio-catalog-export-v0/
  - src/solver_portfolio.rs
  - tests/
  - examples/
  - docs/
  - artifacts/solver-portfolios/
  - specs/index.md
  - specs/_handoff.md
  - loops/ecosystem-productization-selection/
  - loops/grand-plan-integration/
  - loops/_handoff.md
  - docs/grand-plan-v1.md

## In Progress

## Blocked

## Todo

- [x] T001: Implement one bounded canonical export surface for the landed solver portfolio catalog (owner: worker:codex) (scope: src/solver_portfolio.rs, tests/, examples/, docs/, artifacts/solver-portfolios/, specs/, loops/, docs/grand-plan-v1.md) (depends: -)
  - Covers: R001, R002, R003, R004, R005, R006
  - Context: The landed catalog now centralizes the current recommendation matrix inside Rust, but broader ecosystem/tooling consumers still need a canonical machine-readable export instead of scraping docs or recompiling the mapping themselves.
  - Read_allowlist: specs/solver-portfolio-catalog-export-v0/, src/solver_portfolio.rs, docs/pathfinding-program.md, loops/ecosystem-productization-selection/, loops/grand-plan-integration/, specs/index.md, specs/_handoff.md, loops/_handoff.md
  - Reuse_targets: src/solver_portfolio.rs, examples/capture_hierarchical_report.rs, examples/solver_portfolio_catalog.rs
  - Autonomy: high
  - Risk: low
  - Complexity: low
  - Bundle_with: -
  - DoD: the repo has one canonical export command and artifact for the current portfolio catalog, the JSON rows are derived from `SolverPortfolio::catalog()`, docs explain the surface, and tests prove the export parses cleanly with stable row coverage.
  - Validation: cargo test --test solver_portfolio_catalog_v0 --test solver_portfolio_catalog_export_v0; cargo run --example capture_solver_portfolio_catalog; cargo fmt --all; cargo clippy --all-targets --all-features -- -D warnings
  - Escalate if: the packet requires runtime auto-dispatch, a new universal abstraction layer, or solver implementation changes.
  - Verification_mode: required
  - Verification_status: passed
  - Started_at: 2026-03-16T17:50:52Z
  - Completed_at: 2026-03-16T17:50:52Z
  - Completion note: Landed one bounded ecosystem-facing export packet, exposing the current solver portfolio catalog through a canonical JSON example and artifact without widening solver semantics.
  - Validation result: `cargo test --test solver_portfolio_catalog_v0 --test solver_portfolio_catalog_export_v0`, `cargo run --example capture_solver_portfolio_catalog`, `cargo fmt --all`, and `cargo clippy --all-targets --all-features -- -D warnings` passed.
  - Implemented_by: worker:codex
  - Verified_by: worker:codex

## Done

- Packet status: `T001` completed on 2026-03-16; broader ecosystem/productization families remain deferred outside this packet.
