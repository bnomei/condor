# Tasks -- benchmark-scorecard-v0

Meta:
- Spec: benchmark-scorecard-v0 -- public benchmark/report coverage scorecard for the curated surface set
- Depends on:
  - quickstart-suite-v0
- Global scope:
  - specs/04-benchmark-scorecard-v0/
  - src/benchmark_scorecard.rs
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

- [x] T001: Implement one public benchmark/report coverage scorecard over the curated surface set (owner: unassigned) (scope: src/benchmark_scorecard.rs, src/lib.rs, tests/, examples/, docs/, README.md, artifacts/catalogs/, specs/, docs/grand-plan-v1.md) (depends: quickstart-suite-v0/T001)
  - Covers: R001, R002, R003, R004, R005, R006
  - Context: Summarize current benchmark/report coverage for external consumers. Reuse current benchmark docs, README statements, and tracked artifacts. Mark known gaps explicitly instead of implying coverage that does not exist.
  - Read_allowlist: specs/04-benchmark-scorecard-v0/, specs/03-quickstart-suite-v0/, specs/01-public-surface-audit-v0/, README.md, docs/benchmark-harness-v0.md, docs/consumer-surface-index-v0.md, src/consumer_surface_index.rs, artifact paths already referenced by the current public docs, specs/index.md, specs/_handoff.md, docs/grand-plan-v1.md
  - Reuse_targets: README.md, docs/benchmark-harness-v0.md, specs/01-public-surface-audit-v0/, src/consumer_surface_index.rs
  - Autonomy: high
  - Risk: medium
  - Complexity: medium
  - Bundle_with: stability-matrix-v0/T001
  - DoD: one scorecard surface exists, export writes the tracked JSON artifact, docs explain how to read it, and tests prove stable row coverage plus explicit gap handling.
  - Validation: cargo test --test benchmark_scorecard_v0; cargo run --example capture_benchmark_scorecard; cargo fmt --all; cargo clippy --all-targets --all-features -- -D warnings
  - Escalate if: the packet requires new benchmark execution semantics, new benchmark families, or unsupported claims about artifact coverage.
  - Verification_mode: required

## Done

- Packet status: ready for execution after `quickstart-suite-v0/T001`.
