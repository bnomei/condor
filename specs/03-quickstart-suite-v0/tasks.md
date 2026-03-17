# Tasks -- quickstart-suite-v0

Meta:
- Spec: quickstart-suite-v0 -- canonical runnable onboarding suite for the curated public entrypoints
- Depends on:
  - public-api-curation-v0
- Global scope:
  - specs/03-quickstart-suite-v0/
  - docs/
  - examples/
  - tests/
  - README.md
  - specs/index.md
  - specs/_handoff.md
  - docs/grand-plan-v1.md

## In Progress

## Blocked

## Todo

## Todo

## Done

- [x] T001: Build one canonical quickstart suite over the curated public entrypoint map (owner: unassigned) (scope: docs/, examples/, tests/, README.md, specs/, docs/grand-plan-v1.md) (depends: public-api-curation-v0/T001)
  - Covers: R001, R002, R003, R004, R005, R006
  - Context: Provide the main onboarding flow for external users. Reuse the curated entrypoint map, current solver portfolio guidance, and existing public examples. Keep watch-only lanes clearly separate from the endorsed quickstarts.
  - Read_allowlist: specs/03-quickstart-suite-v0/, specs/02-public-api-curation-v0/, README.md, src/lib.rs, src/solver_portfolio.rs, docs/solver-portfolio-integration-guide-v0.md, docs/consumer-surface-index-v0.md, existing example files referenced by the curated map, specs/index.md, specs/_handoff.md, docs/grand-plan-v1.md
  - Reuse_targets: specs/02-public-api-curation-v0/, README.md, docs/solver-portfolio-integration-guide-v0.md, examples/solver_portfolio_api.rs, examples/solver_portfolio_integration_guide.rs
  - Autonomy: high
  - Risk: medium
  - Complexity: medium
  - Bundle_with: benchmark-scorecard-v0/T001
  - DoD: one canonical quickstart doc exists, README points to it, runnable examples align with the curated map, and smoke validation covers the documented suite.
  - Validation: cargo test --test quickstart_suite_v0; cargo run --example solver_portfolio_api; cargo fmt --all; cargo clippy --all-targets --all-features -- -D warnings
  - Escalate if: onboarding requires new algorithm work, a new universal API layer, or contradictory guidance that `public-api-curation-v0` did not resolve.
  - Verification_mode: required

## Done

- Packet status: ready for execution after `public-api-curation-v0/T001`.
