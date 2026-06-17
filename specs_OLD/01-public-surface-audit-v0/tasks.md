# Tasks -- public-surface-audit-v0

Meta:
- Spec: public-surface-audit-v0 -- canonical audit baseline for the current external-facing Condor surfaces
- Depends on:
  - solver-portfolio-api-v0
  - solver-portfolio-catalog-v0
  - solver-portfolio-catalog-export-v0
  - consumer-surface-index-v0
  - interpolated-replanning-capture-catalog-v0
- Global scope:
  - specs/01-public-surface-audit-v0/
  - src/public_surface_audit.rs
  - src/lib.rs
  - tests/
  - examples/
  - docs/
  - README.md
  - artifacts/catalogs/
  - specs/index.md
  - specs/_handoff.md
  - docs/grand-plan-v1.md

## In Progress

## Blocked

## Todo


## Done

- [x] T001: Implement one bounded public-surface audit over the current external-facing Condor surfaces (owner: mayor) (scope: src/public_surface_audit.rs, src/lib.rs, tests/, examples/, docs/, README.md, artifacts/catalogs/, specs/, docs/grand-plan-v1.md) (depends: -)
  - Covers: R001, R002, R003, R004, R005, R006
  - Context: Build the canonical audit baseline for the new `public-readiness` branch. Reuse the current public crate-root exports, README routing, solver portfolio recommendations, consumer-surface discovery index, and replanning capture catalog. Do not add new algorithms, recommendations, or release automation.
  - Read_allowlist: specs/01-public-surface-audit-v0/, src/lib.rs, README.md, src/solver_portfolio.rs, src/consumer_surface_index.rs, src/replanning_capture_catalog.rs, docs/solver-portfolio-integration-guide-v0.md, docs/consumer-surface-index-v0.md, docs/interpolated-replanning-capture-catalog-v0.md, specs/index.md, specs/_handoff.md, docs/grand-plan-v1.md
  - Reuse_targets: src/lib.rs, src/solver_portfolio.rs, src/consumer_surface_index.rs, src/replanning_capture_catalog.rs, README.md
  - Autonomy: high
  - Risk: low
  - Complexity: medium
  - Bundle_with: public-api-curation-v0/T001
  - DoD: one canonical audit catalog exists, the export example writes the tracked JSON artifact, docs explain the audit baseline, and tests prove the expected public surface set and export parse remain stable.
  - Validation: cargo test --test public_surface_audit_v0; cargo run --example capture_public_surface_audit; cargo fmt --all; cargo clippy --all-targets --all-features -- -D warnings
  - Escalate if: the audit requires inventing new public recommendations, removing landed public capabilities, or widening into release automation.
  - Verification_mode: required

- Packet status: implemented and validated; reserve `public-api-curation-v0/T001` next in the `public-readiness` branch.
