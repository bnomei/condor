# Tasks -- community-benchmark-atlas-v0

Meta:
- Spec: community-benchmark-atlas-v0 -- provenance-aware staging of community benchmark families above the current atlas foundation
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

- [ ] T001: Implement one bounded community benchmark atlas expansion over the current Condor atlas foundation (owner: unassigned) (scope: src/, fixtures/, examples/, tests/, docs/, artifacts/, README.md, specs/, docs/grand-plan-v1.md) (depends: -)
  - Covers: R001, R002, R003, R004, R005, R006
  - Context: Stage a provenance-aware community atlas with at least one Moving AI family and one cross-representation flagship family such as Iron Harvest. Reuse the current atlas/report substrate. Keep the packet bounded to staged subsets and manifest exports; do not promise full corpus mirroring or solver-wide parity.
  - Read_allowlist: specs/07-community-benchmark-atlas-v0/, docs/grand-plan-v1.md, README.md, specs/index.md, specs/_handoff.md, src/, fixtures/, examples/, docs/benchmark-scorecard-v0.md
  - Reuse_targets: current atlas foundation code, benchmark scorecard routing, existing artifact/catalog export patterns
  - Autonomy: high
  - Risk: medium
  - Complexity: medium
  - Bundle_with: 08-condor-lab-tui-v0/T001
  - DoD: the repo exposes a canonical community benchmark atlas surface, staged family metadata is provenance-aware, one machine-readable export exists, and docs explain what is local versus upstream.
  - Validation: cargo test --test community_benchmark_atlas_v0; cargo run --example capture_community_benchmark_atlas; cargo fmt --all; cargo clippy --all-targets --all-features -- -D warnings
  - Escalate if: the packet requires full-corpus vendoring, unresolved licensing ambiguity, or solver-specific parity claims beyond staged subsets.
  - Verification_mode: required

## Done

- Packet status: emitted and ready; reserve `T001` next.
