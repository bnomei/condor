# Tasks -- consumer-surface-index-v0

Meta:
- Spec: consumer-surface-index-v0 -- stable discovery index over the landed consumer-facing ecosystem packet set
- Depends on:
  - solver-portfolio-api-v0
  - solver-portfolio-integration-guide-v0
  - solver-portfolio-catalog-v0
  - solver-portfolio-catalog-export-v0
  - interpolated-replanning-capture-catalog-v0
- Global scope:
  - specs/consumer-surface-index-v0/
  - src/consumer_surface_index.rs
  - src/lib.rs
  - tests/
  - examples/
  - docs/
  - README.md
  - artifacts/catalogs/
  - specs/index.md
  - specs/_handoff.md
  - loops/ecosystem-productization-selection/
  - loops/grand-plan-integration/
  - loops/_handoff.md
  - docs/grand-plan-v1.md

## In Progress

## Blocked

## Todo

- [x] T001: Implement one bounded ecosystem discovery index over the landed consumer surfaces (owner: worker:codex) (scope: src/consumer_surface_index.rs, src/lib.rs, tests/, examples/, docs/, README.md, artifacts/catalogs/, specs/, loops/, docs/grand-plan-v1.md) (depends: -)
  - Covers: R001, R002, R003, R004, R005, R006
  - Context: The current productization packet set is now broad enough to benefit from one stable user-facing discovery layer, but still bounded enough to avoid widening into a new abstraction family.
  - Read_allowlist: specs/consumer-surface-index-v0/, src/solver_portfolio.rs, src/replanning_capture_catalog.rs, docs/interpolated-replanning-capture-catalog-v0.md, docs/solver-portfolio-catalog-export-v0.md, docs/solver-portfolio-integration-guide-v0.md, README.md, specs/index.md, specs/_handoff.md, loops/ecosystem-productization-selection/, loops/grand-plan-integration/, loops/_handoff.md
  - Reuse_targets: src/solver_portfolio.rs, src/replanning_capture_catalog.rs, docs/solver-portfolio-catalog-export-v0.md, docs/interpolated-replanning-capture-catalog-v0.md
  - Autonomy: high
  - Risk: low
  - Complexity: low
  - Bundle_with: -
  - DoD: one stable consumer surface index exists, the export example writes a canonical JSON artifact, docs point users to it, and tests prove stable packet coverage plus export parsing.
  - Validation: cargo test --test consumer_surface_index_v0; cargo run --example capture_consumer_surface_index; cargo fmt --all; cargo clippy --all-targets --all-features -- -D warnings
  - Escalate if: the packet requires algorithm changes, runtime dispatch, or a broader generic abstraction layer.
  - Verification_mode: required
  - Verification_status: passed
  - Started_at: 2026-03-16T18:22:56Z
  - Completed_at: 2026-03-16T18:22:56Z
  - Completion note: Landed one bounded ecosystem-facing discovery packet that indexes the current solver-portfolio and replanning consumer surfaces without widening the underlying abstractions.
  - Validation result: cargo test --test consumer_surface_index_v0, cargo run --example capture_consumer_surface_index, cargo fmt --all, and cargo clippy --all-targets --all-features -- -D warnings passed.
  - Implemented_by: worker:codex
  - Verified_by: worker:codex

## Done

- Packet status: T001 completed on 2026-03-16; broader ecosystem/productization families remain deferred outside this packet.
