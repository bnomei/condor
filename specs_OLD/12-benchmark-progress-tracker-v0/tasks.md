# Tasks -- benchmark-progress-tracker-v0

Meta:
- Spec: benchmark-progress-tracker-v0 -- public static tracker over Condor benchmark families, status classes, and best surfaced evidence
- Depends on:
  - benchmark-scorecard-v0
  - 07-community-benchmark-atlas-v0
- Global scope:
  - specs/12-benchmark-progress-tracker-v0/
  - src/
  - artifacts/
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

- [ ] T001: Implement one bounded public benchmark progress tracker over Condor's surfaced benchmark domains and gaps (owner: unassigned) (scope: src/, artifacts/, docs/, examples/, tests/, README.md, specs/, docs/grand-plan-v1.md) (depends: 07-community-benchmark-atlas-v0/T001)
  - Covers: R001, R002, R003, R004, R005, R006
  - Context: Convert Condor's benchmark status from scattered artifacts into one static progress tracker. Reuse the scorecard and atlas work. Keep the first packet export-first and static; do not build a hosted site or competitive leaderboard.
  - Read_allowlist: specs/12-benchmark-progress-tracker-v0/, README.md, docs/benchmark-scorecard-v0.md, artifacts/catalogs/benchmark-scorecard-v0.json, docs/grand-plan-v1.md, future community atlas docs and artifacts once landed
  - Reuse_targets: benchmark scorecard export, public-surface audit patterns, consumer-surface index patterns
  - Autonomy: high
  - Risk: medium
  - Complexity: medium
  - Bundle_with: 08-condor-lab-tui-v0/T001
  - DoD: Condor exposes one public benchmark tracker surface, one canonical export exists, docs explain tracker versus scorecard, and tests prove the expected rows and status classes remain stable.
  - Validation: cargo test --test benchmark_progress_tracker_v0; cargo run --example capture_benchmark_progress_tracker; cargo fmt --all; cargo clippy --all-targets --all-features -- -D warnings
  - Escalate if: the tracker requires a hosted backend, live submissions, or benchmark classes that are not yet grounded in repo-local surfaces.
  - Verification_mode: required

## Done

- Packet status: emitted and ready; reserve `T001` after the dynamic navmesh foundation.
