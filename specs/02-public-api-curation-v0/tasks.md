# Tasks -- public-api-curation-v0

Meta:
- Spec: public-api-curation-v0 -- curated external entrypoint map over the audited public surfaces
- Depends on:
  - public-surface-audit-v0
- Global scope:
  - specs/02-public-api-curation-v0/
  - src/lib.rs
  - tests/
  - docs/
  - README.md
  - specs/index.md
  - specs/_handoff.md
  - docs/grand-plan-v1.md

## In Progress

## Blocked

## Todo

## Done

- [x] T001: Curate one deliberate external entrypoint map over the audited public surface set (owner: unassigned) (scope: src/lib.rs, tests/, docs/, README.md, specs/, docs/grand-plan-v1.md) (depends: public-surface-audit-v0/T001)
  - Covers: R001, R002, R003, R004, R005, R006
  - Context: Use `public-surface-audit-v0` as the canonical inventory. Clarify which crate-root imports and supporting public-readiness surfaces are primary for external adopters. Preserve the split public API shape and avoid new runtime dispatch or universal solver abstractions.
  - Read_allowlist: specs/02-public-api-curation-v0/, specs/01-public-surface-audit-v0/, src/lib.rs, README.md, src/solver_portfolio.rs, src/consumer_surface_index.rs, src/replanning_capture_catalog.rs, docs/solver-portfolio-integration-guide-v0.md, docs/consumer-surface-index-v0.md, docs/interpolated-replanning-capture-catalog-v0.md, specs/index.md, specs/_handoff.md, docs/grand-plan-v1.md
  - Reuse_targets: specs/01-public-surface-audit-v0/, src/lib.rs, README.md, src/solver_portfolio.rs, src/consumer_surface_index.rs
  - Autonomy: high
  - Risk: medium
  - Complexity: medium
  - Bundle_with: quickstart-suite-v0/T001
  - DoD: one curated public entrypoint map exists across crate-root exports and docs, README guidance matches that map, and compile-style tests cover the curated imports.
  - Validation: cargo test --test public_api_curation_v0; cargo fmt --all; cargo clippy --all-targets --all-features -- -D warnings
  - Escalate if: curation would require removing landed public capabilities, changing algorithm semantics, or inventing a universal entrypoint abstraction.
  - Verification_mode: required

- Packet status: ready for execution after `public-surface-audit-v0/T001`.
