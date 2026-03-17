# Tasks -- mapf-foundation-v0

Meta:
- Spec: mapf-foundation-v0 -- first benchmark-compatible classical multi-agent pathfinding substrate for Condor
- Depends on:
  - 07-community-benchmark-atlas-v0
  - public-api-curation-v0
- Global scope:
  - specs/10-mapf-foundation-v0/
  - src/
  - fixtures/
  - tests/
  - examples/
  - docs/
  - artifacts/
  - README.md
  - specs/index.md
  - specs/_handoff.md
  - docs/grand-plan-v1.md

## In Progress

## Blocked

## Todo

- [ ] T001: Implement one bounded classical MAPF foundation over Condor's current grid substrate (owner: unassigned) (scope: src/, fixtures/, tests/, examples/, docs/, artifacts/, README.md, specs/, docs/grand-plan-v1.md) (depends: 07-community-benchmark-atlas-v0/T001)
  - Covers: R001, R002, R003, R004, R005, R006
  - Context: Open a new major problem-model lane for Condor using standard MAPF assumptions and benchmark-compatible terminology. Keep the packet to problem types, validation, fixtures, and benchmark/report substrate; do not yet land CBS, ICBS, or lifelong variants.
  - Read_allowlist: specs/10-mapf-foundation-v0/, README.md, docs/grand-plan-v1.md, current grid model files in src/, current benchmark/report examples, future community atlas docs once landed
  - Reuse_targets: current grid coordinates, current benchmark/report capture patterns, community atlas provenance substrate
  - Autonomy: high
  - Risk: high
  - Complexity: high
  - Bundle_with: 12-benchmark-progress-tracker-v0/T001
  - DoD: Condor exposes a benchmark-compatible classical MAPF substrate with explicit assumptions, plan validation, starter fixtures, and a starter capture/report path.
  - Validation: cargo test --test mapf_foundation_v0; cargo run --example capture_mapf_report; cargo fmt --all; cargo clippy --all-targets --all-features -- -D warnings
  - Escalate if: MAPF assumptions cannot be kept bounded to one classical packet, or if benchmark provenance work is not ready enough to support the starter fixtures honestly.
  - Verification_mode: required

## Done

- Packet status: emitted and ready; reserve `T001` after the preprocessing foundation.
