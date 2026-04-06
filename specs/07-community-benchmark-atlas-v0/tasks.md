# Tasks -- community-benchmark-atlas-v0

Meta:
- Spec: community-benchmark-atlas-v0 -- provenance-aware Condor-owned derived stress families above the current atlas foundation
- Depends on:
  - benchmark-atlas-foundation-v0
  - benchmark-scorecard-v0
- Global scope:
  - specs/07-community-benchmark-atlas-v0/
  - src/
  - fixtures/
  - examples/
  - tests/
  - docs/
  - artifacts/
  - README.md
  - specs/index.md
  - specs/_handoff.md
  - docs/grand-plan-v1.md

## In Progress

## Blocked

## Todo

- (none)

## Done

- [x] T002: Add the export, docs, artifact, and verification surface for the derived atlas (owner: worker:019d6220-d430-7952-8a03-3281a6290093) (scope: examples/, tests/, docs/, artifacts/, README.md, specs/, docs/grand-plan-v1.md) (depends: T001)
  - Started: `2026-04-06T09:30:01Z`
  - Completed: `2026-04-06T09:38:17Z`
  - Covers: R002, R004, R005, R006
  - Context: Export the derived atlas to one canonical machine-readable artifact, document the provenance model and local-versus-upstream boundary, and add integration tests that prove the family rows and scenario rows remain stable.
  - Read_allowlist: specs/07-community-benchmark-atlas-v0/, docs/community-benchmark-derived-research-v0.md, README.md, specs/index.md, specs/_handoff.md, docs/, examples/, tests/, artifacts/
  - Reuse_targets: capture_consumer_surface_index example pattern, benchmark scorecard export pattern, current public-surface docs/tests style
  - Autonomy: high
  - Risk: medium
  - Complexity: medium
  - Bundle_with: 08-condor-lab-tui-v0/T001
  - DoD: one canonical export example and artifact exist, docs explain which community sources influenced each family and how later tooling can browse the local rows, and integration tests cover the derived atlas surface without implying official benchmark parity.
  - Validation: cargo test --test community_benchmark_atlas_v0; cargo run --example capture_community_benchmark_atlas; cargo fmt --all; cargo clippy --all-targets --all-features -- -D warnings
  - Escalate if: the packet requires direct third-party dataset acquisition logic, raw corpus mirroring, or new public claims beyond Condor-owned derived coverage.
  - Verification_mode: required

- [x] T001: Implement the derived atlas core surface and stage the first local families (owner: mayor) (scope: src/, fixtures/) (depends: -)
  - Started: `2026-04-06T09:22:10Z`
  - Completed: `2026-04-06T09:30:01Z`
  - Covers: R001, R002, R003, R004
  - Verification_mode: required
  - DoD: the repo exposes a canonical community atlas API over local derived families, normalized scenario rows exist for locally authored starter scenarios, and the first two source-backed derived families are staged with provenance notes.
  - Validation: cargo test community_benchmark_atlas
  - Reuse_targets: current atlas foundation code, scenario-pack manifest patterns, benchmark_scenario_pack helpers, current atlas provenance structures
  - Escalate_if: the packet requires copying raw third-party benchmark assets, unresolved licensing ambiguity for redistributed files, or new generator work that cannot be justified by the current fixture surface

- Packet status: implemented and validated; `08-condor-lab-tui-v0/T001` is now the next ready dependent packet.
