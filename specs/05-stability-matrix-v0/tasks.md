# Tasks -- stability-matrix-v0

Meta:
- Spec: stability-matrix-v0 -- explicit readiness matrix over curated public surfaces and supporting packets
- Depends on:
  - benchmark-scorecard-v0
- Global scope:
  - specs/05-stability-matrix-v0/
  - src/stability_matrix.rs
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

## Todo

## Done

- [x] T001: Implement one explicit readiness matrix over the curated public surface set (owner: unassigned) (scope: src/stability_matrix.rs, src/lib.rs, tests/, examples/, docs/, README.md, artifacts/catalogs/, specs/, docs/grand-plan-v1.md) (depends: benchmark-scorecard-v0/T001)
  - Covers: R001, R002, R003, R004, R005, R006
  - Context: Convert the current implicit readiness signals into one external-facing matrix. Reuse solver-portfolio statuses, benchmark scorecard evidence, and current productization docs. Preserve the existing watch-only stance for expanding lanes.
  - Read_allowlist: specs/05-stability-matrix-v0/, specs/04-benchmark-scorecard-v0/, specs/02-public-api-curation-v0/, README.md, src/solver_portfolio.rs, src/consumer_surface_index.rs, docs/consumer-surface-index-v0.md, docs/interpolated-replanning-capture-catalog-v0.md, specs/index.md, specs/_handoff.md, docs/grand-plan-v1.md
  - Reuse_targets: specs/04-benchmark-scorecard-v0/, specs/02-public-api-curation-v0/, src/solver_portfolio.rs, src/consumer_surface_index.rs, README.md
  - Autonomy: high
  - Risk: medium
  - Complexity: medium
  - Bundle_with: release-readiness-v0/T001
  - DoD: one stability matrix exists, the export writes the tracked JSON artifact, docs explain the classes, and tests prove the expected classification and evidence routing remain stable.
  - Validation: cargo test --test stability_matrix_v0; cargo run --example capture_stability_matrix; cargo fmt --all; cargo clippy --all-targets --all-features -- -D warnings
  - Escalate if: classification requires changing solver semantics, contradicting current README guidance without audit evidence, or inventing automatic release policy.
  - Verification_mode: required

## Done

- Packet status: ready for execution after `benchmark-scorecard-v0/T001`.
