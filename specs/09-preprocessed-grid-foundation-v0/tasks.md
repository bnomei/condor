# Tasks -- preprocessed-grid-foundation-v0

Meta:
- Spec: preprocessed-grid-foundation-v0 -- reusable preprocess/query substrate for future static-grid acceleration families
- Depends on:
  - any-angle-grid-foundation-v0
  - weighted-grid-and-dijkstra-v0
  - public-api-curation-v0
- Global scope:
  - specs/09-preprocessed-grid-foundation-v0/
  - src/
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

- [ ] T001: Implement one bounded preprocess-once, query-many static-grid foundation above the current grid lane (owner: unassigned) (scope: src/, tests/, examples/, docs/, artifacts/, README.md, specs/, docs/grand-plan-v1.md) (depends: -)
  - Covers: R001, R002, R003, R004, R005, R006
  - Context: Introduce the shared static-grid acceleration substrate for future subgoal, hierarchical, and path-database descendants. Keep the packet at the contract and starter-baseline level; do not yet choose or land a specific acceleration family.
  - Read_allowlist: specs/09-preprocessed-grid-foundation-v0/, README.md, docs/public-api-curation-v0.md, src/grid/mod.rs, src/search.rs, existing grid benchmark and correctness surfaces in src/, tests/, examples/, docs/grand-plan-v1.md
  - Reuse_targets: Grid, Pathfinder, current grid benchmark packs, current capture/report conventions
  - Autonomy: high
  - Risk: medium
  - Complexity: high
  - Bundle_with: 07-community-benchmark-atlas-v0/T001
  - DoD: Condor exposes a reusable preprocessing contract, one starter baseline proves the lane shape, correctness and benchmark surfaces exist, and docs explain the lane's intended future descendants.
  - Validation: cargo test --test preprocessed_grid_foundation_v0; cargo run --example capture_preprocessed_grid_report; cargo fmt --all; cargo clippy --all-targets --all-features -- -D warnings
  - Escalate if: choosing one concrete descendant becomes necessary to define the public contract, or if the lane cannot be staged without a larger benchmark widening first.
  - Verification_mode: required

## Done

- Packet status: emitted and ready; reserve `T001` after the TUI packet.
