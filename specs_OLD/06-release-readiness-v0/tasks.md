# Tasks -- release-readiness-v0

Meta:
- Spec: release-readiness-v0 -- final public-readiness release gate over the emitted public-readiness packet set
- Depends on:
  - stability-matrix-v0
- Global scope:
  - specs/06-release-readiness-v0/
  - src/release_readiness.rs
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

- [ ] (none)

## Done

- [x] T001: Implement one final release-readiness summary over the upstream public-readiness packets (owner: release-agent) (scope: src/release_readiness.rs, src/lib.rs, tests/, examples/, docs/, README.md, artifacts/catalogs/, specs/, docs/grand-plan-v1.md) (depends: stability-matrix-v0/T001)
  - Covers: R001, R002, R003, R004, R005, R006
  - Context: This is the thin integrative packet at the end of the new `public-readiness` branch. Reuse the upstream audit, curation, quickstart, benchmark-scorecard, and stability-matrix surfaces directly. Do not automate crate release or CI publishing.
  - Read_allowlist: specs/06-release-readiness-v0/, specs/05-stability-matrix-v0/, specs/04-benchmark-scorecard-v0/, specs/03-quickstart-suite-v0/, specs/02-public-api-curation-v0/, specs/01-public-surface-audit-v0/, README.md, specs/index.md, specs/_handoff.md, docs/grand-plan-v1.md
  - Reuse_targets: specs/01-public-surface-audit-v0/, specs/02-public-api-curation-v0/, specs/03-quickstart-suite-v0/, specs/04-benchmark-scorecard-v0/, specs/05-stability-matrix-v0/, README.md
  - Autonomy: high
  - Risk: medium
  - Complexity: medium
  - Bundle_with: -
  - DoD: one release-readiness snapshot exists, export writes the tracked JSON artifact, docs describe the manual pre-release checklist, and tests prove the upstream packet references and gate routing remain stable.
  - Validation: cargo test --test release_readiness_v0; cargo run --example capture_release_readiness; cargo fmt --all; cargo clippy --all-targets --all-features -- -D warnings
  - Escalate if: the packet requires release automation, unsupported policy claims, or upstream packet outputs that are not yet implemented.
  - Verification_mode: required

## Done

- Packet status: ready for execution after `stability-matrix-v0/T001`.
